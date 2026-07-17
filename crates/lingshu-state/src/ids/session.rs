//! # Session Database IDS
//!
//! Session persistence and management.
//!
//! This module defines the **business contract** for the Session subsystem.
//! Implementation details (like SurrealDB code) live in `app/`.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use lingshu_types::{AgentError, Message};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub id: String,
    pub source: String,
    pub user_id: Option<String>,
    pub model: Option<String>,
    pub system_prompt: Option<String>,
    pub parent_session_id: Option<String>,
    pub started_at: f64,
    pub ended_at: Option<f64>,
    pub end_reason: Option<String>,
    pub message_count: i64,
    pub tool_call_count: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_read_tokens: i64,
    pub cache_write_tokens: i64,
    pub reasoning_tokens: i64,
    pub estimated_cost_usd: Option<f64>,
    pub title: Option<String>,
    pub handoff_state: Option<String>,
    pub handoff_platform: Option<String>,
    pub handoff_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: String,
    pub source: String,
    pub model: Option<String>,
    pub started_at: f64,
    pub message_count: i64,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub session_id: String,
    pub role: String,
    pub snippet: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InsightsReport {
    pub days: u32,
    pub overview: InsightsOverview,
    pub models: Vec<ModelBreakdown>,
    pub platforms: Vec<PlatformBreakdown>,
    pub top_tools: Vec<ToolUsage>,
    pub daily_activity: Vec<DailyActivity>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InsightsOverview {
    pub total_sessions: u64,
    pub total_messages: u64,
    pub total_tool_calls: u64,
    pub total_input_tokens: u64,
    pub total_output_tokens: u64,
    pub total_cache_read_tokens: u64,
    pub total_cache_write_tokens: u64,
    pub total_reasoning_tokens: u64,
    pub estimated_total_cost_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelBreakdown {
    pub model: String,
    pub sessions: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub estimated_cost_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformBreakdown {
    pub source: String,
    pub sessions: u64,
    pub tool_calls: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolUsage {
    pub name: String,
    pub count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyActivity {
    pub day: String,
    pub sessions: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRichSummary {
    pub id: String,
    pub source: String,
    pub model: Option<String>,
    pub started_at: f64,
    pub message_count: i64,
    pub title: Option<String>,
    pub preview: String,
    pub last_active: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSearchHit {
    pub session: SessionRichSummary,
    pub role: String,
    pub snippet: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionExport {
    pub session: SessionRecord,
    pub messages: Vec<Message>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStats {
    pub total_sessions: i64,
    pub total_messages: i64,
    pub by_source: Vec<(String, i64)>,
    pub db_size_bytes: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredSubGoal {
    pub id: u64,
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredGoalState {
    pub goal_text: Option<String>,
    pub subgoals: Vec<StoredSubGoal>,
    pub status: String,
    pub turns_used: u32,
    pub max_turns: u32,
    pub paused_reason: Option<String>,
    pub last_verdict: Option<String>,
    pub last_reason: Option<String>,
    pub consecutive_parse_failures: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelTransferRecord {
    pub session_id: String,
    pub from_model: String,
    pub to_model: String,
    pub brief: String,
    pub ts: f64,
}

pub type HandoffRecord = ModelTransferRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionHandoffStatus {
    pub state: String,
    pub platform: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSessionHandoff {
    pub session_id: String,
    pub platform: String,
    pub title: Option<String>,
}

#[async_trait]
pub trait SessionStore: Send + Sync {
    async fn save_session(&self, session: &SessionRecord) -> Result<(), AgentError>;
    async fn ensure_session_row(&self, session_id: &str, source: &str, user_id: Option<&str>, model: Option<&str>) -> Result<(), AgentError>;
    async fn save_session_with_messages(&self, session: &SessionRecord, messages: &[Message]) -> Result<(), AgentError>;
    async fn get_session(&self, id: &str) -> Result<Option<SessionRecord>, AgentError>;
    async fn list_sessions(&self, limit: usize) -> Result<Vec<SessionSummary>, AgentError>;
    async fn list_sessions_by_source(&self, source: &str, limit: usize) -> Result<Vec<SessionSummary>, AgentError>;
    async fn list_sessions_rich(&self, source: Option<&str>, limit: usize) -> Result<Vec<SessionRichSummary>, AgentError>;
    async fn delete_session(&self, id: &str) -> Result<(), AgentError>;
    async fn update_session_title(&self, id: &str, title: &str) -> Result<(), AgentError>;
    async fn update_session_model(&self, id: &str, model: &str) -> Result<(), AgentError>;
    async fn end_session(&self, id: &str, reason: &str) -> Result<(), AgentError>;
    async fn reopen_session(&self, id: &str) -> Result<(), AgentError>;
    async fn prune_sessions(&self, older_than_days: u32, source: Option<&str>) -> Result<usize, AgentError>;
    async fn get_session_by_title(&self, title: &str) -> Result<Option<SessionRecord>, AgentError>;
    async fn resolve_session(&self, id_or_title: &str) -> Result<Option<String>, AgentError>;
    async fn resolve_session_by_title(&self, title: &str) -> Result<Option<String>, AgentError>;
    async fn next_title_in_lineage(&self, base_title: &str) -> Result<String, AgentError>;
    async fn save_message(&self, session_id: &str, message: &Message) -> Result<(), AgentError>;
    async fn get_messages(&self, session_id: &str) -> Result<Vec<Message>, AgentError>;
    async fn export_session_jsonl(&self, id: &str) -> Result<Option<SessionExport>, AgentError>;
    async fn export_all_jsonl(&self, source: Option<&str>) -> Result<Vec<SessionExport>, AgentError>;
    async fn replace_messages(&self, session_id: &str, messages: &[Message]) -> Result<(), AgentError>;
    async fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>, AgentError>;
    async fn search_sessions_rich(&self, query: &str, limit: usize) -> Result<Vec<SessionSearchHit>, AgentError>;
    async fn query_insights(&self, days: u32) -> Result<InsightsReport, AgentError>;
    async fn session_statistics(&self) -> Result<SessionStats, AgentError>;
    async fn record_model_transfer(&self, session_id: &str, from_model: &str, to_model: &str, brief: &str) -> Result<(), AgentError>;
    async fn record_handoff(&self, session_id: &str, from_model: &str, to_model: &str, brief: &str) -> Result<(), AgentError>;
    async fn list_model_transfers(&self, session_id: &str) -> Result<Vec<ModelTransferRecord>, AgentError>;
    async fn list_handoffs(&self, session_id: &str) -> Result<Vec<ModelTransferRecord>, AgentError>;
    async fn request_session_handoff(&self, session_id: &str, platform: &str) -> Result<bool, AgentError>;
    async fn get_session_handoff_status(&self, session_id: &str) -> Result<Option<SessionHandoffStatus>, AgentError>;
    async fn list_pending_session_handoffs(&self) -> Result<Vec<PendingSessionHandoff>, AgentError>;
    async fn claim_session_handoff(&self, session_id: &str) -> Result<bool, AgentError>;
    async fn complete_session_handoff(&self, session_id: &str) -> Result<(), AgentError>;
    async fn fail_session_handoff(&self, session_id: &str, error: &str) -> Result<(), AgentError>;
    async fn rebind_session_routing(&self, session_id: &str, source: &str, user_id: Option<&str>) -> Result<(), AgentError>;
    async fn goals_active(&self, session_id: &str) -> Result<StoredGoalState, AgentError>;
    async fn goals_set(&self, session_id: &str, goal_text: &str, max_turns: u32) -> Result<(), AgentError>;
    async fn goals_clear(&self, session_id: &str) -> Result<(), AgentError>;
    async fn goals_push_subgoal(&self, session_id: &str, text: &str) -> Result<(), AgentError>;

    fn sanitize_title(title: &str) -> Result<Option<String>, AgentError> {
        let trimmed = title.trim();
        if trimmed.is_empty() || trimmed.len() > 200 {
            return Ok(None);
        }
        Ok(Some(trimmed.replace('\\', "\\\\").replace('"', "\\\"")))
    }
}
