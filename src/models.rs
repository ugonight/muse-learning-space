use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedContent {
    pub version: u32,
    #[serde(default)]
    pub categories: Vec<SeedCategory>,
    #[serde(default)]
    pub groups: Vec<SeedGroup>,
    #[serde(default)]
    pub topics: Vec<SeedTopic>,
    #[serde(default)]
    pub questions: Vec<SeedQuestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedCategory {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub sort_order: i64,
    #[serde(default)]
    pub question_id_prefix: String,
    #[serde(default)]
    pub extra: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedGroup {
    pub id: String,
    pub category_id: String,
    pub name: String,
    #[serde(default)]
    pub sort_order: i64,
    #[serde(default)]
    pub extra: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedTopic {
    pub id: String,
    pub category_id: String,
    #[serde(default)]
    pub group_id: Option<String>,
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub sort_order: i64,
    #[serde(default)]
    pub blocks: Value,
    #[serde(default)]
    pub extra: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedQuestion {
    pub id: String,
    pub category_id: String,
    pub topic_id: String,
    #[serde(default)]
    pub group_id: Option<String>,
    pub prompt: String,
    #[serde(default)]
    pub code: String,
    pub choices: Vec<String>,
    pub correct_index: i64,
    #[serde(default)]
    pub explanation: String,
    #[serde(default)]
    pub sort_order: i64,
    #[serde(default)]
    pub extra: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressImport {
    pub version: u32,
    #[serde(default)]
    pub topic_progress: Vec<TopicProgressImport>,
    #[serde(default)]
    pub question_progress: Vec<QuestionProgressImport>,
    #[serde(default)]
    pub history: Vec<HistoryImport>,
    #[serde(default)]
    pub answer_events: Vec<AnswerEventImport>,
    #[serde(default)]
    pub sessions: Vec<SessionImport>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicProgressImport {
    pub topic_id: String,
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub memo: String,
    #[serde(default)]
    pub extra: Value,
}

fn default_status() -> String {
    "unmarked".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionProgressImport {
    pub question_id: String,
    #[serde(default)]
    pub recent_results: Vec<bool>,
    #[serde(default)]
    pub answer_count: i64,
    #[serde(default)]
    pub extra: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryImport {
    pub category_id: String,
    pub mode: String,
    #[serde(default)]
    pub topic_id: Option<String>,
    #[serde(default)]
    pub target_label: String,
    pub total_questions: i64,
    pub correct_count: i64,
    pub created_at: String,
    #[serde(default)]
    pub answers: Value,
    #[serde(default)]
    pub extra: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerEventImport {
    pub category_id: String,
    #[serde(default)]
    pub question_id: Option<String>,
    pub is_correct: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionImport {
    pub category_id: String,
    pub payload: Value,
}
