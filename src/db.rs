use crate::models::{ProgressImport, SeedContent};
use anyhow::{Context, Result};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;
use std::path::Path;
use std::str::FromStr;

pub async fn connect(database_path: &str) -> Result<SqlitePool> {
    if let Some(parent) = Path::new(database_path).parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("failed to create database directory {}", parent.display()))?;
        }
    }
    let options = SqliteConnectOptions::from_str(&format!("sqlite://{database_path}"))?
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .with_context(|| format!("failed to open SQLite database at {database_path}"))?;
    init_schema(&pool).await?;
    Ok(pool)
}

async fn init_schema(pool: &SqlitePool) -> Result<()> {
    let statements = [
        "CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS categories (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, note TEXT NOT NULL DEFAULT '',
            sort_order INTEGER NOT NULL DEFAULT 0, question_id_prefix TEXT NOT NULL DEFAULT '',
            source TEXT NOT NULL DEFAULT 'seed')",
        "CREATE TABLE IF NOT EXISTS groups (
            id TEXT PRIMARY KEY, category_id TEXT NOT NULL REFERENCES categories(id),
            name TEXT NOT NULL, sort_order INTEGER NOT NULL DEFAULT 0,
            source TEXT NOT NULL DEFAULT 'seed')",
        "CREATE TABLE IF NOT EXISTS topics (
            id TEXT PRIMARY KEY, category_id TEXT NOT NULL REFERENCES categories(id),
            group_id TEXT REFERENCES groups(id), title TEXT NOT NULL,
            summary TEXT NOT NULL DEFAULT '', tags_json TEXT NOT NULL DEFAULT '[]',
            blocks_json TEXT NOT NULL DEFAULT '[]', extra_json TEXT NOT NULL DEFAULT '{}',
            sort_order INTEGER NOT NULL DEFAULT 0, source TEXT NOT NULL DEFAULT 'seed',
            deleted INTEGER NOT NULL DEFAULT 0)",
        "CREATE TABLE IF NOT EXISTS questions (
            id TEXT PRIMARY KEY, category_id TEXT NOT NULL REFERENCES categories(id),
            topic_id TEXT NOT NULL REFERENCES topics(id), group_id TEXT REFERENCES groups(id),
            prompt TEXT NOT NULL, code TEXT NOT NULL DEFAULT '',
            choices_json TEXT NOT NULL DEFAULT '[]', correct_index INTEGER NOT NULL DEFAULT 0,
            explanation TEXT NOT NULL DEFAULT '', extra_json TEXT NOT NULL DEFAULT '{}',
            sort_order INTEGER NOT NULL DEFAULT 0, source TEXT NOT NULL DEFAULT 'seed',
            deleted INTEGER NOT NULL DEFAULT 0)",
        "CREATE TABLE IF NOT EXISTS topic_progress (
            topic_id TEXT PRIMARY KEY REFERENCES topics(id),
            status TEXT NOT NULL DEFAULT 'unmarked', memo TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL DEFAULT '')",
        "CREATE TABLE IF NOT EXISTS question_progress (
            question_id TEXT PRIMARY KEY REFERENCES questions(id),
            recent_results_json TEXT NOT NULL DEFAULT '[]',
            answer_count INTEGER NOT NULL DEFAULT 0)",
        "CREATE TABLE IF NOT EXISTS quiz_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT, category_id TEXT NOT NULL,
            mode TEXT NOT NULL, topic_id TEXT, target_label TEXT NOT NULL DEFAULT '',
            total_questions INTEGER NOT NULL, correct_count INTEGER NOT NULL,
            answers_json TEXT NOT NULL DEFAULT '[]', created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS answer_events (
            id INTEGER PRIMARY KEY AUTOINCREMENT, category_id TEXT NOT NULL,
            question_id TEXT, is_correct INTEGER NOT NULL, created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS quiz_sessions (
            category_id TEXT PRIMARY KEY, payload_json TEXT NOT NULL,
            updated_at TEXT NOT NULL DEFAULT '')",
        "CREATE TABLE IF NOT EXISTS answer_keys (
            key TEXT PRIMARY KEY, created_at TEXT NOT NULL DEFAULT '')",
    ];
    for stmt in statements {
        sqlx::query(stmt).execute(pool).await?;
    }
    Ok(())
}

/// Idempotently upserts content loaded from `content/`. User-created rows
/// and soft-deleted content rows are preserved (a deleted topic is not
/// resurrected), and progress / history tables are never touched.
/// Content rows keep `source='seed'` for compatibility with existing DBs.
pub async fn import_content(pool: &SqlitePool, seed: &SeedContent) -> Result<()> {
    let mut tx = pool.begin().await?;
    for c in &seed.categories {
        sqlx::query(
            "INSERT INTO categories (id, name, note, sort_order, question_id_prefix, source)
             VALUES (?, ?, ?, ?, ?, 'seed')
             ON CONFLICT(id) DO UPDATE SET name=excluded.name, note=excluded.note,
               sort_order=excluded.sort_order, question_id_prefix=excluded.question_id_prefix
             WHERE categories.source='seed'",
        )
        .bind(&c.id).bind(&c.name).bind(&c.note).bind(c.sort_order).bind(&c.question_id_prefix)
        .execute(&mut *tx).await?;
    }
    for g in &seed.groups {
        sqlx::query(
            "INSERT INTO groups (id, category_id, name, sort_order, source)
             VALUES (?, ?, ?, ?, 'seed')
             ON CONFLICT(id) DO UPDATE SET category_id=excluded.category_id,
               name=excluded.name, sort_order=excluded.sort_order
             WHERE groups.source='seed'",
        )
        .bind(&g.id).bind(&g.category_id).bind(&g.name).bind(g.sort_order)
        .execute(&mut *tx).await?;
    }
    for t in &seed.topics {
        sqlx::query(
            "INSERT INTO topics (id, category_id, group_id, title, summary, tags_json,
               blocks_json, extra_json, sort_order, source, deleted)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 'seed', 0)
             ON CONFLICT(id) DO UPDATE SET category_id=excluded.category_id,
               group_id=excluded.group_id, title=excluded.title, summary=excluded.summary,
               tags_json=excluded.tags_json, blocks_json=excluded.blocks_json,
               extra_json=excluded.extra_json, sort_order=excluded.sort_order
             WHERE topics.source='seed'",
        )
        .bind(&t.id).bind(&t.category_id).bind(&t.group_id).bind(&t.title).bind(&t.summary)
        .bind(serde_json::to_string(&t.tags)?)
        .bind(serde_json::to_string(&t.blocks)?)
        .bind(serde_json::to_string(&t.extra)?)
        .bind(t.sort_order)
        .execute(&mut *tx).await?;
    }
    for q in &seed.questions {
        sqlx::query(
            "INSERT INTO questions (id, category_id, topic_id, group_id, prompt, code,
               choices_json, correct_index, explanation, extra_json, sort_order, source, deleted)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'seed', 0)
             ON CONFLICT(id) DO UPDATE SET category_id=excluded.category_id,
               topic_id=excluded.topic_id, group_id=excluded.group_id, prompt=excluded.prompt,
               code=excluded.code, choices_json=excluded.choices_json,
               correct_index=excluded.correct_index, explanation=excluded.explanation,
               extra_json=excluded.extra_json, sort_order=excluded.sort_order
             WHERE questions.source='seed'",
        )
        .bind(&q.id).bind(&q.category_id).bind(&q.topic_id).bind(&q.group_id).bind(&q.prompt)
        .bind(&q.code)
        .bind(serde_json::to_string(&q.choices)?)
        .bind(q.correct_index).bind(&q.explanation)
        .bind(serde_json::to_string(&q.extra)?)
        .bind(q.sort_order)
        .execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Imports personal progress exactly once (guarded by the meta table), so
/// restarting the app never overwrites progress made in this app.
pub async fn import_progress_once(pool: &SqlitePool, progress: &ProgressImport) -> Result<bool> {
    let done: Option<String> = sqlx::query_scalar("SELECT value FROM meta WHERE key='progress_imported'")
        .fetch_optional(pool).await?;
    if done.is_some() {
        return Ok(false);
    }
    let mut tx = pool.begin().await?;
    for p in &progress.topic_progress {
        sqlx::query(
            "INSERT INTO topic_progress (topic_id, status, memo) VALUES (?, ?, ?)
             ON CONFLICT(topic_id) DO UPDATE SET status=excluded.status, memo=excluded.memo",
        )
        .bind(&p.topic_id).bind(&p.status).bind(&p.memo)
        .execute(&mut *tx).await?;
    }
    for p in &progress.question_progress {
        sqlx::query(
            "INSERT INTO question_progress (question_id, recent_results_json, answer_count)
             VALUES (?, ?, ?)
             ON CONFLICT(question_id) DO UPDATE SET
               recent_results_json=excluded.recent_results_json,
               answer_count=excluded.answer_count",
        )
        .bind(&p.question_id)
        .bind(serde_json::to_string(&p.recent_results)?)
        .bind(p.answer_count)
        .execute(&mut *tx).await?;
    }
    for h in &progress.history {
        sqlx::query(
            "INSERT INTO quiz_history (category_id, mode, topic_id, target_label,
               total_questions, correct_count, answers_json, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&h.category_id).bind(&h.mode).bind(&h.topic_id).bind(&h.target_label)
        .bind(h.total_questions).bind(h.correct_count)
        .bind(serde_json::to_string(&h.answers)?)
        .bind(&h.created_at)
        .execute(&mut *tx).await?;
    }
    for e in &progress.answer_events {
        sqlx::query(
            "INSERT INTO answer_events (category_id, question_id, is_correct, created_at)
             VALUES (?, ?, ?, ?)",
        )
        .bind(&e.category_id).bind(&e.question_id).bind(e.is_correct as i64).bind(&e.created_at)
        .execute(&mut *tx).await?;
    }
    for s in &progress.sessions {
        sqlx::query(
            "INSERT INTO quiz_sessions (category_id, payload_json) VALUES (?, ?)
             ON CONFLICT(category_id) DO UPDATE SET payload_json=excluded.payload_json",
        )
        .bind(&s.category_id)
        .bind(serde_json::to_string(&s.payload)?)
        .execute(&mut *tx).await?;
    }
    sqlx::query("INSERT INTO meta (key, value) VALUES ('progress_imported', '1')")
        .execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(true)
}

pub async fn meta_get(pool: &SqlitePool, key: &str) -> Result<Option<String>> {
    Ok(sqlx::query_scalar("SELECT value FROM meta WHERE key=?")
        .bind(key)
        .fetch_optional(pool)
        .await?)
}

pub async fn meta_set(pool: &SqlitePool, key: &str, value: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO meta (key, value) VALUES (?, ?)
         ON CONFLICT(key) DO UPDATE SET value=excluded.value",
    )
    .bind(key).bind(value)
    .execute(pool).await?;
    Ok(())
}
