use crate::auth;
use crate::AppState;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;

pub type ApiResult = Result<Json<Value>, ApiError>;

pub struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        tracing::error!("database error: {e}");
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, "database error".into())
    }
}

fn bad_request(msg: &str) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.into())
}
fn not_found(msg: &str) -> ApiError {
    ApiError(StatusCode::NOT_FOUND, msg.into())
}

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

fn parse_json(s: &str) -> Value {
    serde_json::from_str(s).unwrap_or(Value::Null)
}

// ---------- health / auth ----------

pub async fn health() -> Json<Value> {
    Json(json!({ "ok": true }))
}

pub fn is_authenticated(state: &AppState, headers: &HeaderMap) -> bool {
    if state.password_hash.is_none() {
        return true;
    }
    match auth::cookie_value(headers, auth::SESSION_COOKIE) {
        Some(token) => auth::verify_session_token(&state.session_secret, &token, Utc::now().timestamp()),
        None => false,
    }
}

pub async fn auth_status(State(state): State<AppState>, headers: HeaderMap) -> Json<Value> {
    Json(json!({
        "authEnabled": state.password_hash.is_some(),
        "authenticated": is_authenticated(&state, &headers),
    }))
}

#[derive(Deserialize)]
pub struct LoginBody {
    password: String,
}

pub async fn login(State(state): State<AppState>, Json(body): Json<LoginBody>) -> Response {
    let Some(expected) = &state.password_hash else {
        return Json(json!({ "ok": true, "authEnabled": false })).into_response();
    };
    // Simple global rate limit: 10 failures within 5 minutes locks login briefly.
    {
        let mut attempts = state.login_failures.lock().unwrap();
        let cutoff = Utc::now().timestamp() - 300;
        attempts.retain(|t| *t > cutoff);
        if attempts.len() >= 10 {
            return (StatusCode::TOO_MANY_REQUESTS,
                    Json(json!({ "error": "ログイン試行が多すぎます。しばらく待ってください。" })))
                .into_response();
        }
    }
    if !auth::verify_password(&body.password, expected) {
        state.login_failures.lock().unwrap().push(Utc::now().timestamp());
        return (StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "パスワードが違います。" })))
            .into_response();
    }
    let token = auth::issue_session_token(&state.session_secret, Utc::now().timestamp());
    let cookie = format!(
        "{}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
        auth::SESSION_COOKIE,
        token,
        auth::SESSION_TTL_SECS
    );
    ([(header::SET_COOKIE, cookie)], Json(json!({ "ok": true }))).into_response()
}

pub async fn logout() -> Response {
    let cookie = format!(
        "{}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0",
        auth::SESSION_COOKIE
    );
    ([(header::SET_COOKIE, cookie)], Json(json!({ "ok": true }))).into_response()
}

// ---------- content ----------

pub async fn get_content(State(state): State<AppState>) -> ApiResult {
    let categories = sqlx::query(
        "SELECT id, name, note, sort_order, question_id_prefix FROM categories ORDER BY sort_order, name",
    )
    .fetch_all(&state.pool).await?;
    let groups = sqlx::query(
        "SELECT id, category_id, name, sort_order FROM groups ORDER BY sort_order, name",
    )
    .fetch_all(&state.pool).await?;
    let topics = sqlx::query(
        "SELECT t.id, t.category_id, t.group_id, t.title, t.summary, t.tags_json,
                t.blocks_json, t.extra_json, t.sort_order, t.source,
                COALESCE(p.status, 'unmarked') AS status, COALESCE(p.memo, '') AS memo
         FROM topics t LEFT JOIN topic_progress p ON p.topic_id = t.id
         WHERE t.deleted = 0 ORDER BY t.sort_order, t.title",
    )
    .fetch_all(&state.pool).await?;

    Ok(Json(json!({
        "categories": categories.iter().map(|r| json!({
            "id": r.get::<String, _>("id"), "name": r.get::<String, _>("name"),
            "note": r.get::<String, _>("note"), "sortOrder": r.get::<i64, _>("sort_order"),
            "questionIdPrefix": r.get::<String, _>("question_id_prefix"),
        })).collect::<Vec<_>>(),
        "groups": groups.iter().map(|r| json!({
            "id": r.get::<String, _>("id"), "categoryId": r.get::<String, _>("category_id"),
            "name": r.get::<String, _>("name"), "sortOrder": r.get::<i64, _>("sort_order"),
        })).collect::<Vec<_>>(),
        "topics": topics.iter().map(|r| json!({
            "id": r.get::<String, _>("id"), "categoryId": r.get::<String, _>("category_id"),
            "groupId": r.get::<Option<String>, _>("group_id"),
            "title": r.get::<String, _>("title"), "summary": r.get::<String, _>("summary"),
            "tags": parse_json(&r.get::<String, _>("tags_json")),
            "blocks": parse_json(&r.get::<String, _>("blocks_json")),
            "extra": parse_json(&r.get::<String, _>("extra_json")),
            "sortOrder": r.get::<i64, _>("sort_order"), "source": r.get::<String, _>("source"),
            "status": r.get::<String, _>("status"), "memo": r.get::<String, _>("memo"),
        })).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTopicBody {
    category_id: String,
    #[serde(default)]
    group_id: Option<String>,
    #[serde(default)]
    group_name: Option<String>,
    title: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    body: String,
    #[serde(default)]
    blocks: Option<Value>,
}

fn unique_id(prefix: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{prefix}-{:x}", nanos)
}

pub async fn create_topic(State(state): State<AppState>, Json(body): Json<CreateTopicBody>) -> ApiResult {
    if body.title.trim().is_empty() {
        return Err(bad_request("タイトルを入力してください。"));
    }
    let cat: Option<String> = sqlx::query_scalar("SELECT id FROM categories WHERE id=?")
        .bind(&body.category_id).fetch_optional(&state.pool).await?;
    if cat.is_none() {
        return Err(not_found("カテゴリが見つかりません。"));
    }
    let mut group_id = body.group_id.clone();
    if group_id.is_none() {
        if let Some(name) = body.group_name.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let existing: Option<String> = sqlx::query_scalar(
                "SELECT id FROM groups WHERE category_id=? AND name=?",
            )
            .bind(&body.category_id).bind(name)
            .fetch_optional(&state.pool).await?;
            group_id = Some(match existing {
                Some(id) => id,
                None => {
                    let id = unique_id("user-group");
                    let next: i64 = sqlx::query_scalar(
                        "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM groups WHERE category_id=?",
                    )
                    .bind(&body.category_id).fetch_one(&state.pool).await?;
                    sqlx::query("INSERT INTO groups (id, category_id, name, sort_order, source) VALUES (?, ?, ?, ?, 'user')")
                        .bind(&id).bind(&body.category_id).bind(name).bind(next)
                        .execute(&state.pool).await?;
                    id
                }
            });
        }
    }
    let blocks = body.blocks.unwrap_or_else(|| {
        if body.body.trim().is_empty() {
            json!([])
        } else {
            json!([{ "type": "section", "heading": "解説", "body": body.body }])
        }
    });
    let id = unique_id("user-topic");
    let next: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM topics WHERE category_id=?",
    )
    .bind(&body.category_id).fetch_one(&state.pool).await?;
    sqlx::query(
        "INSERT INTO topics (id, category_id, group_id, title, summary, tags_json, blocks_json, sort_order, source)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'user')",
    )
    .bind(&id).bind(&body.category_id).bind(&group_id).bind(body.title.trim())
    .bind(&body.summary)
    .bind(serde_json::to_string(&body.tags).unwrap())
    .bind(serde_json::to_string(&blocks).unwrap())
    .bind(next)
    .execute(&state.pool).await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTopicBody {
    title: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    group_id: Option<String>,
    #[serde(default)]
    blocks: Option<Value>,
}

pub async fn update_topic(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UpdateTopicBody>,
) -> ApiResult {
    let existing: Option<String> = sqlx::query_scalar(
        "SELECT blocks_json FROM topics WHERE id=? AND deleted=0",
    )
    .bind(&id).fetch_optional(&state.pool).await?;
    let Some(existing_blocks) = existing else {
        return Err(not_found("トピックが見つかりません。"));
    };
    let blocks_json = match &body.blocks {
        Some(b) => serde_json::to_string(b).unwrap(),
        None => existing_blocks,
    };
    sqlx::query(
        "UPDATE topics SET title=?, summary=?, tags_json=?, group_id=?, blocks_json=? WHERE id=?",
    )
    .bind(body.title.trim()).bind(&body.summary)
    .bind(serde_json::to_string(&body.tags).unwrap())
    .bind(&body.group_id).bind(blocks_json).bind(&id)
    .execute(&state.pool).await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn delete_topic(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult {
    let mut tx = state.pool.begin().await?;
    let res = sqlx::query("UPDATE topics SET deleted=1 WHERE id=? AND deleted=0")
        .bind(&id).execute(&mut *tx).await?;
    if res.rows_affected() == 0 {
        return Err(not_found("トピックが見つかりません。"));
    }
    sqlx::query("UPDATE questions SET deleted=1 WHERE topic_id=?")
        .bind(&id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct ProgressBody {
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    memo: Option<String>,
}

pub async fn update_topic_progress(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<ProgressBody>,
) -> ApiResult {
    if let Some(status) = &body.status {
        if !["unmarked", "understood", "review"].contains(&status.as_str()) {
            return Err(bad_request("理解度の値が不正です。"));
        }
    }
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM topics WHERE id=? AND deleted=0")
        .bind(&id).fetch_optional(&state.pool).await?;
    if exists.is_none() {
        return Err(not_found("トピックが見つかりません。"));
    }
    sqlx::query(
        "INSERT INTO topic_progress (topic_id, status, memo, updated_at)
         VALUES (?, COALESCE(?, 'unmarked'), COALESCE(?, ''), ?)
         ON CONFLICT(topic_id) DO UPDATE SET
           status = COALESCE(?, topic_progress.status),
           memo = COALESCE(?, topic_progress.memo),
           updated_at = excluded.updated_at",
    )
    .bind(&id).bind(&body.status).bind(&body.memo).bind(now_iso())
    .bind(&body.status).bind(&body.memo)
    .execute(&state.pool).await?;
    Ok(Json(json!({ "ok": true })))
}

// ---------- quiz ----------

pub async fn get_quiz_data(State(state): State<AppState>) -> ApiResult {
    let questions = sqlx::query(
        "SELECT q.id, q.category_id, q.topic_id, q.group_id, q.prompt, q.code,
                q.choices_json, q.correct_index, q.explanation, q.extra_json, q.sort_order,
                t.title AS topic_title, COALESCE(tp.status, 'unmarked') AS topic_status,
                COALESCE(qp.recent_results_json, '[]') AS recent_results_json,
                COALESCE(qp.answer_count, 0) AS answer_count
         FROM questions q
         JOIN topics t ON t.id = q.topic_id
         LEFT JOIN topic_progress tp ON tp.topic_id = q.topic_id
         LEFT JOIN question_progress qp ON qp.question_id = q.id
         WHERE q.deleted = 0 AND t.deleted = 0
         ORDER BY q.category_id, q.sort_order, q.id",
    )
    .fetch_all(&state.pool).await?;
    let history = sqlx::query(
        "SELECT id, category_id, mode, topic_id, target_label, total_questions,
                correct_count, answers_json, created_at
         FROM quiz_history ORDER BY created_at DESC, id DESC LIMIT 100",
    )
    .fetch_all(&state.pool).await?;
    let sessions = sqlx::query("SELECT category_id, payload_json, updated_at FROM quiz_sessions")
        .fetch_all(&state.pool).await?;
    let events = sqlx::query(
        "SELECT category_id, question_id, is_correct, created_at FROM answer_events
         ORDER BY created_at ASC, id ASC LIMIT 5000",
    )
    .fetch_all(&state.pool).await?;

    Ok(Json(json!({
        "questions": questions.iter().map(|r| json!({
            "id": r.get::<String, _>("id"), "categoryId": r.get::<String, _>("category_id"),
            "topicId": r.get::<String, _>("topic_id"),
            "groupId": r.get::<Option<String>, _>("group_id"),
            "prompt": r.get::<String, _>("prompt"), "code": r.get::<String, _>("code"),
            "choices": parse_json(&r.get::<String, _>("choices_json")),
            "correctIndex": r.get::<i64, _>("correct_index"),
            "explanation": r.get::<String, _>("explanation"),
            "extra": parse_json(&r.get::<String, _>("extra_json")),
            "topicTitle": r.get::<String, _>("topic_title"),
            "topicStatus": r.get::<String, _>("topic_status"),
            "recentResults": parse_json(&r.get::<String, _>("recent_results_json")),
            "answerCount": r.get::<i64, _>("answer_count"),
        })).collect::<Vec<_>>(),
        "history": history.iter().map(|r| json!({
            "id": r.get::<i64, _>("id"), "categoryId": r.get::<String, _>("category_id"),
            "mode": r.get::<String, _>("mode"),
            "topicId": r.get::<Option<String>, _>("topic_id"),
            "targetLabel": r.get::<String, _>("target_label"),
            "totalQuestions": r.get::<i64, _>("total_questions"),
            "correctCount": r.get::<i64, _>("correct_count"),
            "answers": parse_json(&r.get::<String, _>("answers_json")),
            "createdAt": r.get::<String, _>("created_at"),
        })).collect::<Vec<_>>(),
        "sessions": sessions.iter().map(|r| json!({
            "categoryId": r.get::<String, _>("category_id"),
            "payload": parse_json(&r.get::<String, _>("payload_json")),
            "updatedAt": r.get::<String, _>("updated_at"),
        })).collect::<Vec<_>>(),
        "answerEvents": events.iter().map(|r| json!({
            "categoryId": r.get::<String, _>("category_id"),
            "questionId": r.get::<Option<String>, _>("question_id"),
            "isCorrect": r.get::<i64, _>("is_correct") != 0,
            "createdAt": r.get::<String, _>("created_at"),
        })).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateQuestionBody {
    category_id: String,
    topic_id: String,
    prompt: String,
    #[serde(default)]
    code: String,
    choices: Vec<String>,
    correct_index: i64,
    #[serde(default)]
    explanation: String,
}

/// Next display ID for a prefix, e.g. AZ-063. Deleted questions still count,
/// so IDs are never reused.
pub fn next_question_id(prefix: &str, existing_ids: &[String]) -> String {
    let mut max = 0i64;
    for id in existing_ids {
        if let Some(rest) = id.strip_prefix(&format!("{prefix}-")) {
            if let Ok(n) = rest.parse::<i64>() {
                max = max.max(n);
            }
        }
    }
    format!("{prefix}-{:03}", max + 1)
}

pub async fn create_question(State(state): State<AppState>, Json(body): Json<CreateQuestionBody>) -> ApiResult {
    if body.prompt.trim().is_empty() || body.choices.len() < 2 {
        return Err(bad_request("問題文と2つ以上の選択肢が必要です。"));
    }
    if body.correct_index < 0 || body.correct_index as usize >= body.choices.len() {
        return Err(bad_request("正解の選択肢が不正です。"));
    }
    let topic = sqlx::query("SELECT group_id FROM topics WHERE id=? AND category_id=? AND deleted=0")
        .bind(&body.topic_id).bind(&body.category_id)
        .fetch_optional(&state.pool).await?;
    let Some(topic) = topic else {
        return Err(not_found("トピックが見つかりません。"));
    };
    let prefix: String = sqlx::query_scalar("SELECT question_id_prefix FROM categories WHERE id=?")
        .bind(&body.category_id).fetch_optional(&state.pool).await?
        .ok_or_else(|| not_found("カテゴリが見つかりません。"))?;
    let prefix = if prefix.is_empty() { "Q".to_string() } else { prefix };
    let existing: Vec<String> = sqlx::query_scalar("SELECT id FROM questions WHERE category_id=?")
        .bind(&body.category_id).fetch_all(&state.pool).await?;
    let id = next_question_id(&prefix, &existing);
    let sort_order = id.rsplit('-').next().and_then(|n| n.parse::<i64>().ok()).unwrap_or(0);
    sqlx::query(
        "INSERT INTO questions (id, category_id, topic_id, group_id, prompt, code, choices_json,
           correct_index, explanation, sort_order, source)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'user')",
    )
    .bind(&id).bind(&body.category_id).bind(&body.topic_id)
    .bind(topic.get::<Option<String>, _>("group_id"))
    .bind(body.prompt.trim()).bind(&body.code)
    .bind(serde_json::to_string(&body.choices).unwrap())
    .bind(body.correct_index).bind(&body.explanation).bind(sort_order)
    .execute(&state.pool).await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerBody {
    question_id: String,
    is_correct: bool,
    #[serde(default)]
    result_key: Option<String>,
}

/// Records one answer: updates the recent-3 results (gold/silver/bronze),
/// appends an answer event, and marks the topic for review when wrong.
/// A repeated resultKey is ignored so retries do not double-count.
pub async fn record_answer(State(state): State<AppState>, Json(body): Json<AnswerBody>) -> ApiResult {
    let question = sqlx::query(
        "SELECT category_id, topic_id FROM questions WHERE id=? AND deleted=0",
    )
    .bind(&body.question_id).fetch_optional(&state.pool).await?;
    let Some(question) = question else {
        return Err(not_found("問題が見つかりません。"));
    };
    let category_id: String = question.get("category_id");
    let topic_id: String = question.get("topic_id");

    let mut tx = state.pool.begin().await?;
    if let Some(key) = &body.result_key {
        let inserted = sqlx::query("INSERT OR IGNORE INTO answer_keys (key, created_at) VALUES (?, ?)")
            .bind(key).bind(now_iso()).execute(&mut *tx).await?;
        if inserted.rows_affected() == 0 {
            tx.commit().await?;
            return Ok(Json(json!({ "ok": true, "duplicate": true })));
        }
    }
    let current: Option<(String, i64)> = sqlx::query_as(
        "SELECT recent_results_json, answer_count FROM question_progress WHERE question_id=?",
    )
    .bind(&body.question_id).fetch_optional(&mut *tx).await?;
    let (mut recent, count) = match current {
        Some((json_str, count)) => (
            serde_json::from_str::<Vec<bool>>(&json_str).unwrap_or_default(),
            count,
        ),
        None => (Vec::new(), 0),
    };
    recent.push(body.is_correct);
    if recent.len() > 3 {
        recent.drain(..recent.len() - 3);
    }
    sqlx::query(
        "INSERT INTO question_progress (question_id, recent_results_json, answer_count)
         VALUES (?, ?, ?)
         ON CONFLICT(question_id) DO UPDATE SET
           recent_results_json=excluded.recent_results_json,
           answer_count=excluded.answer_count",
    )
    .bind(&body.question_id)
    .bind(serde_json::to_string(&recent).unwrap())
    .bind(count + 1)
    .execute(&mut *tx).await?;
    sqlx::query(
        "INSERT INTO answer_events (category_id, question_id, is_correct, created_at)
         VALUES (?, ?, ?, ?)",
    )
    .bind(&category_id).bind(&body.question_id).bind(body.is_correct as i64).bind(now_iso())
    .execute(&mut *tx).await?;
    if !body.is_correct {
        sqlx::query(
            "INSERT INTO topic_progress (topic_id, status, memo, updated_at)
             VALUES (?, 'review', '', ?)
             ON CONFLICT(topic_id) DO UPDATE SET status='review', updated_at=excluded.updated_at",
        )
        .bind(&topic_id).bind(now_iso())
        .execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(Json(json!({ "ok": true, "recentResults": recent, "answerCount": count + 1 })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryAnswer {
    question_id: String,
    selected_index: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryBody {
    category_id: String,
    mode: String,
    #[serde(default)]
    topic_id: Option<String>,
    #[serde(default)]
    target_label: String,
    answers: Vec<HistoryAnswer>,
}

/// Saves a completed quiz to history. The score is recomputed server-side.
/// Per-question progress is recorded separately via /quiz/answer.
pub async fn save_history(State(state): State<AppState>, Json(body): Json<HistoryBody>) -> ApiResult {
    if body.answers.is_empty() {
        return Err(bad_request("回答がありません。"));
    }
    let mut correct = 0i64;
    let mut answers_json = Vec::new();
    for a in &body.answers {
        let row = sqlx::query("SELECT topic_id, correct_index FROM questions WHERE id=?")
            .bind(&a.question_id).fetch_optional(&state.pool).await?;
        let Some(row) = row else {
            return Err(not_found("問題が見つかりません。"));
        };
        let correct_index: i64 = row.get("correct_index");
        let is_correct = a.selected_index == correct_index;
        if is_correct {
            correct += 1;
        }
        answers_json.push(json!({
            "questionId": a.question_id,
            "topicId": row.get::<String, _>("topic_id"),
            "selectedIndex": a.selected_index,
            "correctIndex": correct_index,
            "isCorrect": is_correct,
        }));
    }
    let total = body.answers.len() as i64;
    let result = sqlx::query(
        "INSERT INTO quiz_history (category_id, mode, topic_id, target_label,
           total_questions, correct_count, answers_json, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&body.category_id).bind(&body.mode).bind(&body.topic_id).bind(&body.target_label)
    .bind(total).bind(correct)
    .bind(serde_json::to_string(&answers_json).unwrap())
    .bind(now_iso())
    .execute(&state.pool).await?;
    Ok(Json(json!({
        "id": result.last_insert_rowid(), "totalQuestions": total, "correctCount": correct,
    })))
}

#[derive(Deserialize)]
pub struct SessionBody {
    payload: Value,
}

pub async fn save_session(
    State(state): State<AppState>,
    Path(category_id): Path<String>,
    Json(body): Json<SessionBody>,
) -> ApiResult {
    sqlx::query(
        "INSERT INTO quiz_sessions (category_id, payload_json, updated_at) VALUES (?, ?, ?)
         ON CONFLICT(category_id) DO UPDATE SET payload_json=excluded.payload_json,
           updated_at=excluded.updated_at",
    )
    .bind(&category_id)
    .bind(serde_json::to_string(&body.payload).unwrap())
    .bind(now_iso())
    .execute(&state.pool).await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn delete_session(
    State(state): State<AppState>,
    Path(category_id): Path<String>,
) -> ApiResult {
    sqlx::query("DELETE FROM quiz_sessions WHERE category_id=?")
        .bind(&category_id).execute(&state.pool).await?;
    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::next_question_id;

    #[test]
    fn next_id_never_reuses() {
        let existing = vec!["AZ-001".into(), "AZ-062".into(), "AZ-010".into()];
        assert_eq!(next_question_id("AZ", &existing), "AZ-063");
        assert_eq!(next_question_id("CPP", &[]), "CPP-001");
    }
}
