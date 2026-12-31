pub mod auth;
pub mod db;
pub mod models;
pub mod routes;

use anyhow::{Context, Result};
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde_json::json;
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    /// SHA-256 hex of the configured password, if auth is enabled.
    pub password_hash: Option<String>,
    pub session_secret: String,
    pub login_failures: Arc<Mutex<Vec<i64>>>,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_path: String,
    pub seed_path: PathBuf,
    pub progress_import_path: PathBuf,
    pub static_dir: PathBuf,
    pub password_hash: Option<String>,
    pub session_secret: Option<String>,
}

impl Config {
    pub fn from_env() -> Self {
        let password_hash = match std::env::var("APP_PASSWORD_HASH") {
            Ok(h) if !h.trim().is_empty() => Some(h.trim().to_lowercase()),
            _ => match std::env::var("APP_PASSWORD") {
                Ok(p) if !p.is_empty() => Some(auth::sha256_hex(&p)),
                _ => None,
            },
        };
        Self {
            host: std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into()),
            port: std::env::var("PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8080),
            database_path: std::env::var("DATABASE_PATH")
                .unwrap_or_else(|_| "data/app.db".into()),
            seed_path: std::env::var("CONTENT_SEED_PATH")
                .unwrap_or_else(|_| "seed/content.json".into())
                .into(),
            progress_import_path: std::env::var("PROGRESS_IMPORT_PATH")
                .unwrap_or_else(|_| "data/progress-import.json".into())
                .into(),
            static_dir: std::env::var("STATIC_DIR")
                .unwrap_or_else(|_| "frontend/dist".into())
                .into(),
            password_hash,
            session_secret: std::env::var("SESSION_SECRET").ok().filter(|s| !s.is_empty()),
        }
    }
}

async fn require_auth(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    if routes::is_authenticated(&state, request.headers()) {
        next.run(request).await
    } else {
        (StatusCode::UNAUTHORIZED, Json(json!({ "error": "ログインが必要です。" }))).into_response()
    }
}

pub fn build_app(state: AppState, static_dir: &PathBuf) -> Router {
    let protected = Router::new()
        .route("/api/content", get(routes::get_content))
        .route("/api/topics", post(routes::create_topic))
        .route("/api/topics/{id}", put(routes::update_topic).delete(routes::delete_topic))
        .route("/api/topics/{id}/progress", put(routes::update_topic_progress))
        .route("/api/quiz/data", get(routes::get_quiz_data))
        .route("/api/quiz/questions", post(routes::create_question))
        .route("/api/quiz/answer", post(routes::record_answer))
        .route("/api/quiz/history", post(routes::save_history))
        .route("/api/quiz/sessions/{category_id}", put(routes::save_session).delete(routes::delete_session))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth));

    let mut app = Router::new()
        .route("/api/health", get(routes::health))
        .route("/api/auth/status", get(routes::auth_status))
        .route("/api/auth/login", post(routes::login))
        .route("/api/auth/logout", post(routes::logout))
        .merge(protected)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let index = static_dir.join("index.html");
    if index.exists() {
        let serve = ServeDir::new(static_dir).fallback(ServeFile::new(index));
        app = app.fallback_service(serve);
    } else {
        tracing::warn!(
            "static dir {} not found; serving API only (build the frontend or set STATIC_DIR)",
            static_dir.display()
        );
    }
    app
}

fn generate_secret() -> String {
    let mut buf = [0u8; 32];
    {
        use std::io::Read;
        if let Ok(mut file) = std::fs::File::open("/dev/urandom") {
            if file.read_exact(&mut buf).is_ok() {
                return buf.iter().map(|b| format!("{b:02x}")).collect();
            }
        }
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    auth::sha256_hex(&format!("{}-{}", nanos, std::process::id()))
}

pub async fn prepare_state(config: &Config) -> Result<AppState> {
    let pool = db::connect(&config.database_path).await?;

    if config.seed_path.exists() {
        let raw = std::fs::read_to_string(&config.seed_path)
            .with_context(|| format!("failed to read seed {}", config.seed_path.display()))?;
        let seed: models::SeedContent = serde_json::from_str(&raw)
            .with_context(|| format!("failed to parse seed {}", config.seed_path.display()))?;
        db::import_seed(&pool, &seed).await?;
        tracing::info!(
            "seed imported: {} categories, {} topics, {} questions",
            seed.categories.len(),
            seed.topics.len(),
            seed.questions.len()
        );
    } else {
        tracing::warn!("seed file {} not found; starting without seed content", config.seed_path.display());
    }

    if config.progress_import_path.exists() {
        let raw = std::fs::read_to_string(&config.progress_import_path)?;
        let progress: models::ProgressImport = serde_json::from_str(&raw)
            .with_context(|| format!("failed to parse {}", config.progress_import_path.display()))?;
        if db::import_progress_once(&pool, &progress).await? {
            tracing::info!("personal progress imported from {}", config.progress_import_path.display());
        }
    }

    let session_secret = match &config.session_secret {
        Some(s) => s.clone(),
        None => match db::meta_get(&pool, "session_secret").await? {
            Some(s) => s,
            None => {
                let s = generate_secret();
                db::meta_set(&pool, "session_secret", &s).await?;
                s
            }
        },
    };

    Ok(AppState {
        pool,
        password_hash: config.password_hash.clone(),
        session_secret,
        login_failures: Arc::new(Mutex::new(Vec::new())),
    })
}

pub async fn run(config: Config) -> Result<()> {
    let state = prepare_state(&config).await?;
    let app = build_app(state, &config.static_dir);
    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("failed to bind {addr}"))?;
    tracing::info!("learning-space listening on http://{addr}");
    if config.password_hash.is_none() {
        tracing::info!("password auth is disabled (set APP_PASSWORD or APP_PASSWORD_HASH to enable)");
    }
    axum::serve(listener, app).await?;
    Ok(())
}
