use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use learning_space::{build_app, prepare_state, Config};
use serde_json::{json, Value};
use std::path::PathBuf;
use tower::ServiceExt;

fn test_config(name: &str, password: Option<&str>) -> Config {
    let dir = std::env::temp_dir().join(format!("learning-space-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    Config {
        host: "127.0.0.1".into(),
        port: 0,
        database_path: dir.join("app.db").to_string_lossy().into_owned(),
        content_dir: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content"),
        progress_import_path: dir.join("progress-import.json"),
        static_dir: dir.join("no-static"),
        password_hash: password.map(learning_space::auth::sha256_hex),
        session_secret: Some("test-secret".into()),
    }
}

async fn call(app: &axum::Router, method: &str, uri: &str, body: Option<Value>, cookie: Option<&str>) -> (StatusCode, Value, Option<String>) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        builder = builder.header(header::COOKIE, c);
    }
    let req = match body {
        Some(b) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let set_cookie = res.headers().get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok()).map(|s| s.to_string());
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
    let value: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value, set_cookie)
}

#[tokio::test]
async fn content_counts_and_quiz_flow() {
    let config = test_config("flow", None);
    let state = prepare_state(&config).await.unwrap();
    let app = build_app(state, &config.static_dir);

    let (status, content, _) = call(&app, "GET", "/api/content", None, None).await;
    assert_eq!(status, StatusCode::OK);
    let topics = content["topics"].as_array().unwrap();
    assert_eq!(topics.len(), 36);
    assert_eq!(topics.iter().filter(|t| t["categoryId"] == "rust").count(), 17);
    assert_eq!(topics.iter().filter(|t| t["categoryId"] == "azure-az-900").count(), 9);
    assert_eq!(topics.iter().filter(|t| t["categoryId"] == "cpp").count(), 10);
    assert_eq!(content["categories"].as_array().unwrap().len(), 3);

    let (status, quiz, _) = call(&app, "GET", "/api/quiz/data", None, None).await;
    assert_eq!(status, StatusCode::OK);
    let questions = quiz["questions"].as_array().unwrap();
    assert_eq!(questions.len(), 106);
    assert_eq!(questions.iter().filter(|q| q["categoryId"] == "azure-az-900").count(), 82);
    assert_eq!(questions.iter().filter(|q| q["categoryId"] == "rust").count(), 14);
    assert_eq!(questions.iter().filter(|q| q["categoryId"] == "cpp").count(), 10);

    // Answer RS-001 wrong: recent results recorded, topic marked for review.
    let rs1 = questions.iter().find(|q| q["id"] == "RS-001").unwrap().clone();
    let topic_id = rs1["topicId"].as_str().unwrap().to_string();
    let (status, ans, _) = call(&app, "POST", "/api/quiz/answer",
        Some(json!({ "questionId": "RS-001", "isCorrect": false, "resultKey": "test-1" })), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ans["answerCount"], 1);
    // Duplicate resultKey does not double-count.
    let (_, dup, _) = call(&app, "POST", "/api/quiz/answer",
        Some(json!({ "questionId": "RS-001", "isCorrect": false, "resultKey": "test-1" })), None).await;
    assert_eq!(dup["duplicate"], true);

    let (_, content2, _) = call(&app, "GET", "/api/content", None, None).await;
    let topic = content2["topics"].as_array().unwrap().iter()
        .find(|t| t["id"] == topic_id.as_str()).unwrap();
    assert_eq!(topic["status"], "review");

    // Session save / resume / delete.
    let payload = json!({ "mode": "all", "index": 2, "pendingSelectedIndex": 1 });
    let (status, _, _) = call(&app, "PUT", "/api/quiz/sessions/rust",
        Some(json!({ "payload": payload })), None).await;
    assert_eq!(status, StatusCode::OK);
    let (_, quiz2, _) = call(&app, "GET", "/api/quiz/data", None, None).await;
    let sessions = quiz2["sessions"].as_array().unwrap();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0]["payload"]["pendingSelectedIndex"], 1);
    let (status, _, _) = call(&app, "DELETE", "/api/quiz/sessions/rust", None, None).await;
    assert_eq!(status, StatusCode::OK);

    // History save recomputes the score.
    let correct = rs1["correctIndex"].as_i64().unwrap();
    let (status, hist, _) = call(&app, "POST", "/api/quiz/history", Some(json!({
        "categoryId": "rust", "mode": "all", "targetLabel": "test",
        "answers": [{ "questionId": "RS-001", "selectedIndex": correct }]
    })), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(hist["correctCount"], 1);

    // Adding a question assigns the next ID in the category.
    let (status, created, _) = call(&app, "POST", "/api/quiz/questions", Some(json!({
        "categoryId": "rust", "topicId": topic_id, "prompt": "test?",
        "choices": ["a", "b"], "correctIndex": 0, "explanation": "because"
    })), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(created["id"], "RS-015");
}

#[tokio::test]
async fn auth_protects_api_when_enabled() {
    let config = test_config("auth", Some("secret-password"));
    let state = prepare_state(&config).await.unwrap();
    let app = build_app(state, &config.static_dir);

    let (status, _, _) = call(&app, "GET", "/api/content", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, _) = call(&app, "POST", "/api/auth/login",
        Some(json!({ "password": "wrong" })), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, cookie) = call(&app, "POST", "/api/auth/login",
        Some(json!({ "password": "secret-password" })), None).await;
    assert_eq!(status, StatusCode::OK);
    let cookie = cookie.expect("session cookie");
    assert!(cookie.contains("HttpOnly"));
    assert!(cookie.contains("SameSite=Lax"));
    let pair = cookie.split(';').next().unwrap().to_string();

    let (status, _, _) = call(&app, "GET", "/api/content", None, Some(&pair)).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn progress_import_runs_once() {
    let mut config = test_config("import", None);
    let progress = json!({
        "version": 1,
        "topicProgress": [{ "topicId": "1", "status": "review", "memo": "memo" }],
        "questionProgress": [{ "questionId": "AZ-001", "recentResults": [true, true], "answerCount": 2 }],
        "history": [],
        "answerEvents": [],
        "sessions": []
    });
    std::fs::write(&config.progress_import_path, progress.to_string()).unwrap();
    let state = prepare_state(&config).await.unwrap();
    let app = build_app(state, &config.static_dir);
    let (_, content, _) = call(&app, "GET", "/api/content", None, None).await;
    let topic = content["topics"].as_array().unwrap().iter()
        .find(|t| t["id"] == "1").unwrap().clone();
    assert_eq!(topic["status"], "review");
    assert_eq!(topic["memo"], "memo");
    // Second startup must not re-import (meta guard).
    config.session_secret = Some("test-secret".into());
    let state2 = prepare_state(&config).await.unwrap();
    let app2 = build_app(state2, &config.static_dir);
    let (_, quiz, _) = call(&app2, "GET", "/api/quiz/data", None, None).await;
    let q = quiz["questions"].as_array().unwrap().iter()
        .find(|q| q["id"] == "AZ-001").unwrap();
    assert_eq!(q["answerCount"], 2);
}
