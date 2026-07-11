//! SurrealDB session database implementation.
//!
//! This module provides the same API as the SQLite version but uses SurrealDB
//! as the storage backend. SurrealDB offers:
//! - Vector search for semantic similarity
//! - Full-text search (FTS)
//! - Schema-less flexibility
//! - ACID transactions

use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use surrealdb::engine::any::{connect, Any};
use surrealdb::Surreal;

use edgecrab_types::{AgentError, Message, Role};

// ── Public types (same as SQLite version) ──────────────────────────────

/// Full session record for persistence.
#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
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

/// Lightweight session summary for list views.
#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct SessionSummary {
    pub id: String,
    pub source: String,
    pub model: Option<String>,
    pub started_at: f64,
    pub message_count: i64,
    pub title: Option<String>,
}

/// Full-text search result.
#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct SearchResult {
    pub session_id: String,
    pub role: String,
    pub snippet: String,
    pub score: f64,
}

/// Complete insights report.
#[derive(Debug, Clone, Serialize, Deserialize, Default, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct InsightsReport {
    pub days: u32,
    pub overview: InsightsOverview,
    pub models: Vec<ModelBreakdown>,
    pub platforms: Vec<PlatformBreakdown>,
    pub top_tools: Vec<ToolUsage>,
    pub daily_activity: Vec<DailyActivity>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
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

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct ModelBreakdown {
    pub model: String,
    pub sessions: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub estimated_cost_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct PlatformBreakdown {
    pub source: String,
    pub sessions: u64,
    pub tool_calls: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct ToolUsage {
    pub name: String,
    pub count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct DailyActivity {
    pub day: String,
    pub sessions: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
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

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct SessionSearchHit {
    pub session: SessionRichSummary,
    pub role: String,
    pub snippet: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct SessionExport {
    pub session: SessionRecord,
    pub messages: Vec<Message>,
}

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct SessionStats {
    pub total_sessions: i64,
    pub total_messages: i64,
    pub by_source: Vec<(String, i64)>,
    pub db_size_bytes: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct StoredSubGoal {
    pub id: u64,
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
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

// ── SessionDb (SurrealDB implementation) ───────────────────────────────

/// Session database backed by SurrealDB.
pub struct SessionDb {
    db: Arc<Surreal<Any>>,
}

impl SessionDb {
    /// Open (or create) the database.
    ///
    /// - For memory database: pass `Path::new("memory://")` or any path containing "memory"
    /// - For file database: pass a file path (will use RocksDB storage)
    pub fn open(path: &Path) -> Result<Self, AgentError> {
        let path_str = path.to_string_lossy();

        // Detect in-memory mode
        let connection_str = if path_str == "memory://" || path_str == ":memory:" {
            "memory".to_string()
        } else {
            // Use RocksDB for file-based storage
            format!("rocksdb:{}", path_str)
        };

        let db = block_on(async {
            let db = connect(&connection_str).await?;
            db.use_ns("ec").await?;
            db.use_db("sessions").await?;
            Ok::<_, surrealdb::Error>(db)
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))?;

        Ok(Self {
            db: Arc::new(db),
        })
    }

    /// Open an in-memory database (for testing).
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, AgentError> {
        Self::open(Path::new(":memory:"))
    }

    // ── Session CRUD ──────────────────────────────────────────────────

    pub fn save_session(&self, session: &SessionRecord) -> Result<(), AgentError> {
        // Clone values for binding (SurrealDB 3.x requires owned values)
        let id = session.id.clone();
        let source = session.source.clone();
        let user_id = session.user_id.clone();
        let model = session.model.clone();
        let system_prompt = session.system_prompt.clone();
        let parent_session_id = session.parent_session_id.clone();
        let started_at = session.started_at;
        let ended_at = session.ended_at;
        let end_reason = session.end_reason.clone();
        let message_count = session.message_count;
        let tool_call_count = session.tool_call_count;
        let input_tokens = session.input_tokens;
        let output_tokens = session.output_tokens;
        let cache_read_tokens = session.cache_read_tokens;
        let cache_write_tokens = session.cache_write_tokens;
        let reasoning_tokens = session.reasoning_tokens;
        let estimated_cost_usd = session.estimated_cost_usd;
        let title = session.title.clone();
        let handoff_state = session.handoff_state.clone();
        let handoff_platform = session.handoff_platform.clone();
        let handoff_error = session.handoff_error.clone();

        block_on(async {
            let query = "CREATE type::thing('session', $id) SET
                source = $source,
                user_id = $user_id,
                model = $model,
                system_prompt = $system_prompt,
                parent_session_id = $parent_session_id,
                started_at = $started_at,
                ended_at = $ended_at,
                end_reason = $end_reason,
                message_count = $message_count,
                tool_call_count = $tool_call_count,
                input_tokens = $input_tokens,
                output_tokens = $output_tokens,
                cache_read_tokens = $cache_read_tokens,
                cache_write_tokens = $cache_write_tokens,
                reasoning_tokens = $reasoning_tokens,
                estimated_cost_usd = $estimated_cost_usd,
                title = $title,
                handoff_state = $handoff_state,
                handoff_platform = $handoff_platform,
                handoff_error = $handoff_error";

            self.db
                .query(query)
                .bind(("id", id))
                .bind(("source", source))
                .bind(("user_id", user_id))
                .bind(("model", model))
                .bind(("system_prompt", system_prompt))
                .bind(("parent_session_id", parent_session_id))
                .bind(("started_at", started_at))
                .bind(("ended_at", ended_at))
                .bind(("end_reason", end_reason))
                .bind(("message_count", message_count))
                .bind(("tool_call_count", tool_call_count))
                .bind(("input_tokens", input_tokens))
                .bind(("output_tokens", output_tokens))
                .bind(("cache_read_tokens", cache_read_tokens))
                .bind(("cache_write_tokens", cache_write_tokens))
                .bind(("reasoning_tokens", reasoning_tokens))
                .bind(("estimated_cost_usd", estimated_cost_usd))
                .bind(("title", title))
                .bind(("handoff_state", handoff_state))
                .bind(("handoff_platform", handoff_platform))
                .bind(("handoff_error", handoff_error))
                .await?;

            Ok::<_, surrealdb::Error>(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn save_session_with_messages(
        &self,
        session: &SessionRecord,
        messages: &[Message],
    ) -> Result<(), AgentError> {
        self.save_session(session)?;
        for msg in messages {
            self.save_message(&session.id, msg)?;
        }
        Ok(())
    }

    pub fn get_session(&self, id: &str) -> Result<Option<SessionRecord>, AgentError> {
        let id = id.to_string();
        block_on(async {
            let result: Option<SessionRecord> = self.db
                .query("SELECT * FROM session WHERE id = type::thing('session', $id)")
                .bind(("id", id))
                .await?
                .take(0)?;

            Ok(result)
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn list_sessions(&self, limit: usize) -> Result<Vec<SessionSummary>, AgentError> {
        block_on(async {
            let result: Vec<SessionRecord> = self.db
                .query("SELECT * FROM session ORDER BY started_at DESC LIMIT $limit")
                .bind(("limit", limit))
                .await?
                .take(0)?;

            Ok(result.into_iter().map(|s| SessionSummary {
                id: s.id,
                source: s.source,
                model: s.model,
                started_at: s.started_at,
                message_count: s.message_count,
                title: s.title,
            }).collect())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn delete_session(&self, id: &str) -> Result<(), AgentError> {
        let id = id.to_string();
        block_on(async {
            self.db
                .query("DELETE message WHERE session_id = $id")
                .bind(("id", id.clone()))
                .await?;

            self.db
                .query("DELETE session WHERE id = type::thing('session', $id)")
                .bind(("id", id))
                .await?;

            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn update_session_title(&self, id: &str, title: &str) -> Result<(), AgentError> {
        let cleaned = Self::sanitize_title(title)?;
        let id = id.to_string();
        block_on(async {
            self.db
                .query("UPDATE session SET title = $title WHERE id = type::thing('session', $id)")
                .bind(("id", id))
                .bind(("title", cleaned))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn update_session_model(&self, id: &str, model: &str) -> Result<(), AgentError> {
        let id = id.to_string();
        let model = model.to_string();
        block_on(async {
            self.db
                .query("UPDATE session SET model = $model WHERE id = type::thing('session', $id)")
                .bind(("id", id))
                .bind(("model", model))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn end_session(&self, id: &str, reason: &str) -> Result<(), AgentError> {
        let now = chrono::Utc::now().timestamp_millis() as f64 / 1000.0;
        let id = id.to_string();
        let reason = reason.to_string();
        block_on(async {
            self.db
                .query("UPDATE session SET ended_at = $ts, end_reason = $reason WHERE id = type::thing('session', $id)")
                .bind(("id", id))
                .bind(("ts", now))
                .bind(("reason", reason))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn reopen_session(&self, id: &str) -> Result<(), AgentError> {
        let id = id.to_string();
        block_on(async {
            self.db
                .query("UPDATE session SET ended_at = NONE, end_reason = NONE WHERE id = type::thing('session', $id)")
                .bind(("id", id))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn close(&self) {
        // SurrealDB in-memory mode doesn't need explicit close
    }

    // ── Title utilities ────────────────────────────────────────────────

    pub fn sanitize_title(title: &str) -> Result<Option<String>, AgentError> {
        let trimmed = title.trim();
        if trimmed.is_empty() || trimmed.len() > 200 {
            return Ok(None);
        }
        Ok(Some(trimmed.replace('\\', "\\\\").replace('"', "\\\"")))
    }

    pub fn get_session_by_title(&self, title: &str) -> Result<Option<SessionRecord>, AgentError> {
        let title = title.to_string();
        block_on(async {
            let result: Vec<SessionRecord> = self.db
                .query("SELECT * FROM session WHERE title = $title LIMIT 1")
                .bind(("title", title))
                .await?
                .take(0)?;
            Ok(result.into_iter().next())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn resolve_session(&self, id_or_title: &str) -> Result<Option<String>, AgentError> {
        if let Some(session) = self.get_session(id_or_title)? {
            return Ok(Some(session.id));
        }
        self.resolve_session_by_title(id_or_title)
    }

    pub fn resolve_session_by_title(&self, title: &str) -> Result<Option<String>, AgentError> {
        self.get_session_by_title(title).map(|opt| opt.map(|s| s.id))
    }

    pub fn next_title_in_lineage(&self, base_title: &str) -> Result<String, AgentError> {
        let pattern = format!("{}%", base_title);
        block_on(async {
            let result: Vec<SessionRecord> = self.db
                .query("SELECT title FROM session WHERE title LIKE $pattern ORDER BY started_at DESC LIMIT 100")
                .bind(("pattern", pattern))
                .await?
                .take(0)?;

            let mut max_suffix = 0;
            for session in result {
                if let Some(title) = session.title {
                    if title == base_title {
                        continue;
                    }
                    if let Some(suffix) = title.strip_prefix(&format!("{}#", base_title)) {
                        if let Ok(n) = suffix.parse::<u32>() {
                            max_suffix = max_suffix.max(n);
                        }
                    }
                }
            }

            Ok(format!("{}#{}", base_title, max_suffix + 1))
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    // ── Message CRUD ───────────────────────────────────────────────────

    pub fn save_message(&self, session_id: &str, message: &Message) -> Result<(), AgentError> {
        let session_id = session_id.to_string();
        let content = message.content.clone();
        let role = message.role.to_string();
        let created_at = message.created_at.unwrap_or_else(|| {
            chrono::Utc::now().timestamp_millis() as f64 / 1000.0
        });

        block_on(async {
            self.db
                .query("CREATE message SET
                    session_id = $session_id,
                    role = $role,
                    content = $content,
                    created_at = $created_at")
                .bind(("session_id", session_id))
                .bind(("role", role))
                .bind(("content", content))
                .bind(("created_at", created_at))
                .await?;

            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn get_messages(&self, session_id: &str) -> Result<Vec<Message>, AgentError> {
        let session_id = session_id.to_string();
        block_on(async {
            let result: Vec<MessageRow> = self.db
                .query("SELECT * FROM message WHERE session_id = $session_id ORDER BY created_at ASC")
                .bind(("session_id", session_id))
                .await?
                .take(0)?;

            Ok(result.into_iter().map(|m| Message {
                role: Role::from_str(&m.role).unwrap_or(Role::User),
                content: m.content,
                reasoning: None,
                tool_calls: None,
                tool_call_id: None,
                created_at: Some(m.created_at),
                name: None,
            }).collect())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn replace_messages(&self, session_id: &str, messages: &[Message]) -> Result<(), AgentError> {
        let session_id = session_id.to_string();
        let message_count = messages.len() as i64;
        block_on(async {
            // Delete existing messages
            self.db
                .query("DELETE message WHERE session_id = $session_id")
                .bind(("session_id", session_id.clone()))
                .await?;

            // Insert new messages
            for msg in messages {
                self.save_message(&session_id, msg)?;
            }

            // Update message count
            self.db
                .query("UPDATE session SET message_count = $count WHERE id = type::thing('session', $session_id)")
                .bind(("session_id", session_id))
                .bind(("count", message_count))
                .await?;

            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    // ── Search (placeholder for vector/FTS) ─────────────────────────────

    pub fn search(&self, _query: &str, _limit: usize) -> Result<Vec<SearchResult>, AgentError> {
        // TODO: Implement vector search with SurrealDB
        Ok(Vec::new())
    }

    pub fn search_sessions_rich(
        &self,
        _query: &str,
        _limit: usize,
    ) -> Result<Vec<SessionSearchHit>, AgentError> {
        // TODO: Implement vector + FTS search
        Ok(Vec::new())
    }

    // ── Insights (placeholder) ─────────────────────────────────────────

    pub fn query_insights(&self, _days: u32) -> Result<InsightsReport, AgentError> {
        // TODO: Implement insights aggregation
        Ok(InsightsReport::default())
    }

    // ── Model Transfer / Handoff ───────────────────────────────────────

    pub fn record_model_transfer(
        &self,
        session_id: &str,
        from_model: &str,
        to_model: &str,
        brief: &str,
    ) -> Result<(), AgentError> {
        let ts = chrono::Utc::now().timestamp_millis() as f64 / 1000.0;
        let session_id = session_id.to_string();
        let from_model = from_model.to_string();
        let to_model = to_model.to_string();
        let brief = brief.to_string();
        block_on(async {
            self.db
                .query("CREATE model_transfer SET
                    session_id = $session_id,
                    from_model = $from_model,
                    to_model = $to_model,
                    brief = $brief,
                    ts = $ts")
                .bind(("session_id", session_id))
                .bind(("from_model", from_model))
                .bind(("to_model", to_model))
                .bind(("brief", brief))
                .bind(("ts", ts))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn record_handoff(
        &self,
        session_id: &str,
        from_model: &str,
        to_model: &str,
        brief: &str,
    ) -> Result<(), AgentError> {
        self.record_model_transfer(session_id, from_model, to_model, brief)
    }

    pub fn list_model_transfers(&self, session_id: &str) -> Result<Vec<ModelTransferRecord>, AgentError> {
        let session_id = session_id.to_string();
        block_on(async {
            let result: Vec<ModelTransferRecord> = self.db
                .query("SELECT * FROM model_transfer WHERE session_id = $session_id ORDER BY ts DESC")
                .bind(("session_id", session_id))
                .await?
                .take(0)?;
            Ok(result)
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn list_handoffs(&self, session_id: &str) -> Result<Vec<ModelTransferRecord>, AgentError> {
        self.list_model_transfers(session_id)
    }

    // ── Session Handoff (platform) ─────────────────────────────────────

    pub fn request_session_handoff(&self, session_id: &str, platform: &str) -> Result<(), AgentError> {
        let session_id = session_id.to_string();
        let platform = platform.to_string();
        block_on(async {
            self.db
                .query("UPDATE session SET handoff_state = 'pending', handoff_platform = $platform WHERE id = type::thing('session', $id)")
                .bind(("id", session_id))
                .bind(("platform", platform))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn get_session_handoff_status(&self, session_id: &str) -> Result<Option<SessionHandoffStatus>, AgentError> {
        block_on(async {
            let result: Option<SessionRecord> = self.get_session(session_id)?;
            Ok(result.map(|s| SessionHandoffStatus {
                state: s.handoff_state.unwrap_or_default(),
                platform: s.handoff_platform,
                error: s.handoff_error,
            }))
        })
    }

    pub fn list_pending_session_handoffs(&self) -> Result<Vec<PendingSessionHandoff>, AgentError> {
        block_on(async {
            let result: Vec<SessionRecord> = self.db
                .query("SELECT * FROM session WHERE handoff_state = 'pending'")
                .await?
                .take(0)?;

            Ok(result.into_iter().map(|s| PendingSessionHandoff {
                session_id: s.id,
                platform: s.handoff_platform.unwrap_or_default(),
                title: s.title,
            }).collect())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn claim_session_handoff(&self, session_id: &str) -> Result<bool, AgentError> {
        let session_id = session_id.to_string();
        block_on(async {
            let result: Vec<SessionRecord> = self.db
                .query("UPDATE session SET handoff_state = 'running' WHERE id = type::thing('session', $id) AND handoff_state = 'pending' RETURN BEFORE")
                .bind(("id", session_id))
                .await?
                .take(0)?;
            Ok(!result.is_empty())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn complete_session_handoff(&self, session_id: &str) -> Result<(), AgentError> {
        let session_id = session_id.to_string();
        block_on(async {
            self.db
                .query("UPDATE session SET handoff_state = 'completed', handoff_error = NONE WHERE id = type::thing('session', $id)")
                .bind(("id", session_id))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn fail_session_handoff(&self, session_id: &str, error: &str) -> Result<(), AgentError> {
        let truncated = if error.chars().count() > 500 {
            error.chars().take(500).collect::<String>()
        } else {
            error.to_string()
        };
        let session_id = session_id.to_string();
        block_on(async {
            self.db
                .query("UPDATE session SET handoff_state = 'failed', handoff_error = $error WHERE id = type::thing('session', $id)")
                .bind(("id", session_id))
                .bind(("error", truncated))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn rebind_session_routing(
        &self,
        session_id: &str,
        source: &str,
        user_id: Option<&str>,
    ) -> Result<(), AgentError> {
        let session_id = session_id.to_string();
        let source = source.to_string();
        let user_id = user_id.map(|s| s.to_string());
        block_on(async {
            self.db
                .query("UPDATE session SET source = $source, user_id = $user_id WHERE id = type::thing('session', $id)")
                .bind(("id", session_id))
                .bind(("source", source))
                .bind(("user_id", user_id))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    // ── Additional session methods ──────────────────────────────────────

    pub fn list_sessions_by_source(
        &self,
        source: &str,
        limit: usize,
        include_ended: bool,
    ) -> Result<Vec<SessionSummary>, AgentError> {
        let source = source.to_string();
        block_on(async {
            let query = if include_ended {
                "SELECT * FROM session WHERE source = $source ORDER BY started_at DESC LIMIT $limit"
            } else {
                "SELECT * FROM session WHERE source = $source AND ended_at IS NONE ORDER BY started_at DESC LIMIT $limit"
            };
            let result: Vec<SessionRecord> = self.db
                .query(query)
                .bind(("source", source))
                .bind(("limit", limit))
                .await?
                .take(0)?;

            Ok(result.into_iter().map(|s| SessionSummary {
                id: s.id,
                source: s.source,
                model: s.model,
                started_at: s.started_at,
                message_count: s.message_count,
                title: s.title,
            }).collect())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn list_sessions_rich(
        &self,
        limit: usize,
        source_filter: Option<&str>,
    ) -> Result<Vec<SessionRichSummary>, AgentError> {
        let source_filter = source_filter.map(|s| s.to_string());
        block_on(async {
            let query = match source_filter {
                Some(_) => "SELECT * FROM session WHERE source = $source ORDER BY started_at DESC LIMIT $limit",
                None => "SELECT * FROM session ORDER BY started_at DESC LIMIT $limit",
            };
            let result: Vec<SessionRecord> = self.db
                .query(query)
                .bind(("source", source_filter))
                .bind(("limit", limit))
                .await?
                .take(0)?;

            Ok(result.into_iter().map(|s| SessionRichSummary {
                id: s.id,
                source: s.source,
                model: s.model,
                started_at: s.started_at,
                message_count: s.message_count,
                title: s.title,
                preview: String::new(),
                last_active: s.started_at,
            }).collect())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn prune_sessions(
        &self,
        older_than_days: u32,
        keep_sessions: &[String],
    ) -> Result<u32, AgentError> {
        let cutoff = chrono::Utc::now()
            .checked_sub_signed(chrono::Duration::days(older_than_days as i64))
            .map(|dt| dt.timestamp_millis() as f64 / 1000.0)
            .unwrap_or(0.0);

        block_on(async {
            // Delete messages first
            self.db
                .query("DELETE message WHERE session_id IN (SELECT id FROM session WHERE started_at < $cutoff)")
                .bind(("cutoff", cutoff))
                .await?;

            // Delete sessions not in keep list
            let result: Vec<SessionRecord> = self.db
                .query("DELETE session WHERE started_at < $cutoff AND id NOT IN $keep RETURN BEFORE")
                .bind(("cutoff", cutoff))
                .bind(("keep", keep_sessions.to_vec()))
                .await?
                .take(0)?;

            Ok(result.len() as u32)
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn export_session_jsonl(&self, id: &str) -> Result<Option<SessionExport>, AgentError> {
        let session = self.get_session(id)?;
        if session.is_none() {
            return Ok(None);
        }
        let messages = self.get_messages(id)?;
        Ok(Some(SessionExport {
            session: session.unwrap(),
            messages,
        }))
    }

    pub fn export_all_jsonl(&self, source: Option<&str>) -> Result<Vec<SessionExport>, AgentError> {
        let source = source.map(|s| s.to_string());
        block_on(async {
            let query = match source {
                Some(_) => "SELECT * FROM session WHERE source = $source",
                None => "SELECT * FROM session",
            };
            let sessions: Vec<SessionRecord> = self.db
                .query(query)
                .bind(("source", source))
                .await?
                .take(0)?;

            let mut exports = Vec::new();
            for session in sessions {
                let messages = self.get_messages(&session.id)?;
                exports.push(SessionExport {
                    session,
                    messages,
                });
            }
            Ok(exports)
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn session_statistics(&self) -> Result<SessionStats, AgentError> {
        block_on(async {
            let total_sessions: i64 = self.db
                .query("SELECT count() FROM session GROUP ALL")
                .await?
                .take(0)
                .map(|v: Vec<serde_json::Value>| v.into_iter().next())
                .unwrap_or(None)
                .and_then(|v| v.get("count").and_then(|c| c.as_i64()))
                .unwrap_or(0);

            let total_messages: i64 = self.db
                .query("SELECT count() FROM message GROUP ALL")
                .await?
                .take(0)
                .map(|v: Vec<serde_json::Value>| v.into_iter().next())
                .unwrap_or(None)
                .and_then(|v| v.get("count").and_then(|c| c.as_i64()))
                .unwrap_or(0);

            Ok(SessionStats {
                total_sessions,
                total_messages,
                by_source: Vec::new(),
                db_size_bytes: 0,
            })
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn split_session(
        &self,
        session_id: &str,
        split_at_idx: usize,
        new_title: Option<&str>,
    ) -> Result<String, AgentError> {
        let messages = self.get_messages(session_id)?;
        if split_at_idx >= messages.len() {
            return Err(AgentError::Database("split_at_idx out of bounds".into()));
        }

        let old_session = self.get_session(session_id)?
            .ok_or_else(|| AgentError::Database("session not found".into()))?;

        // Create new session
        let new_id = uuid::Uuid::new_v4().to_string();
        let new_session = SessionRecord {
            id: new_id.clone(),
            source: old_session.source,
            user_id: old_session.user_id,
            model: old_session.model,
            system_prompt: old_session.system_prompt,
            parent_session_id: Some(session_id.to_string()),
            started_at: messages[split_at_idx].created_at.unwrap_or(0.0),
            ended_at: None,
            end_reason: None,
            message_count: (messages.len() - split_at_idx) as i64,
            tool_call_count: 0,
            input_tokens: 0,
            output_tokens: 0,
            cache_read_tokens: 0,
            cache_write_tokens: 0,
            reasoning_tokens: 0,
            estimated_cost_usd: None,
            title: new_title.map(|s| s.to_string()),
            handoff_state: None,
            handoff_platform: None,
            handoff_error: None,
        };

        self.save_session(&new_session)?;

        // Save messages to new session
        for msg in &messages[split_at_idx..] {
            self.save_message(&new_id, msg)?;
        }

        // Update old session
        self.replace_messages(session_id, &messages[..split_at_idx])?;
        self.end_session(session_id, "split")?;

        Ok(new_id)
    }

    pub fn ensure_session_row(
        &self,
        session_id: &str,
        source: &str,
        started_at: f64,
        model: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<(), AgentError> {
        if self.get_session(session_id)?.is_none() {
            let session = SessionRecord {
                id: session_id.to_string(),
                source: source.to_string(),
                user_id: user_id.map(|s| s.to_string()),
                model: model.map(|s| s.to_string()),
                system_prompt: None,
                parent_session_id: None,
                started_at,
                ended_at: None,
                end_reason: None,
                message_count: 0,
                tool_call_count: 0,
                input_tokens: 0,
                output_tokens: 0,
                cache_read_tokens: 0,
                cache_write_tokens: 0,
                reasoning_tokens: 0,
                estimated_cost_usd: None,
                title: None,
                handoff_state: None,
                handoff_platform: None,
                handoff_error: None,
            };
            self.save_session(&session)?;
        }
        Ok(())
    }

    // ── Goals (Persistent Goals) ────────────────────────────────────────

    pub fn goals_active(&self, session_id: &str) -> Result<StoredGoalState, AgentError> {
        let session_id = session_id.to_string();
        block_on(async {
            let result: Option<GoalRow> = self.db
                .query("SELECT * FROM goal WHERE session_id = $session_id")
                .bind(("session_id", session_id))
                .await?
                .take(0)?;

            match result {
                Some(g) => Ok(StoredGoalState {
                    goal_text: Some(g.goal_text),
                    subgoals: g.subgoals.into_iter().map(|sg| StoredSubGoal {
                        id: sg.id,
                        text: sg.text,
                        done: sg.done,
                    }).collect(),
                    status: g.status,
                    turns_used: g.turns_used,
                    max_turns: g.max_turns,
                    paused_reason: g.paused_reason,
                    last_verdict: g.last_verdict,
                    last_reason: g.last_reason,
                    consecutive_parse_failures: g.consecutive_parse_failures,
                }),
                None => Ok(StoredGoalState::default()),
            }
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn goals_set(&self, session_id: &str, goal_text: &str, max_turns: u32) -> Result<(), AgentError> {
        let session_id = session_id.to_string();
        let goal_text = goal_text.to_string();
        block_on(async {
            // Clear existing goal
            self.db
                .query("DELETE goal WHERE session_id = $session_id")
                .bind(("session_id", session_id.clone()))
                .await?;

            // Create new goal
            self.db
                .query("CREATE goal SET
                    session_id = $session_id,
                    goal_text = $goal_text,
                    subgoals = [],
                    status = 'active',
                    turns_used = 0,
                    max_turns = $max_turns")
                .bind(("session_id", session_id))
                .bind(("goal_text", goal_text))
                .bind(("max_turns", max_turns))
                .await?;

            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn goals_clear(&self, session_id: &str) -> Result<(), AgentError> {
        let session_id = session_id.to_string();
        block_on(async {
            self.db
                .query("DELETE goal WHERE session_id = $session_id")
                .bind(("session_id", session_id))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn goals_push_subgoal(&self, session_id: &str, text: &str) -> Result<(), AgentError> {
        let goal = self.goals_active(session_id)?;
        let new_id = goal.subgoals.iter().map(|sg| sg.id).max().unwrap_or(0) + 1;

        let session_id = session_id.to_string();
        let text = text.to_string();
        block_on(async {
            self.db
                .query("UPDATE goal SET subgoals += [{ id: $id, text: $text, done: false }] WHERE session_id = $session_id")
                .bind(("session_id", session_id))
                .bind(("id", new_id))
                .bind(("text", text))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn goals_complete_subgoal(&self, session_id: &str, _subgoal_id: u64) -> Result<(), AgentError> {
        // TODO: Update specific subgoal
        Ok(())
    }

    pub fn goals_clear_subgoals(&self, session_id: &str) -> Result<u32, AgentError> {
        let goal = self.goals_active(session_id)?;
        let count = goal.subgoals.len() as u32;

        let session_id = session_id.to_string();
        block_on(async {
            self.db
                .query("UPDATE goal SET subgoals = [] WHERE session_id = $session_id")
                .bind(("session_id", session_id))
                .await?;
            Ok(count)
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn goals_remove_subgoal(&self, session_id: &str, _subgoal_id: u64) -> Result<(), AgentError> {
        // TODO: Remove specific subgoal
        Ok(())
    }

    pub fn goals_pause(&self, session_id: &str, reason: &str) -> Result<(), AgentError> {
        let session_id = session_id.to_string();
        let reason = reason.to_string();
        block_on(async {
            self.db
                .query("UPDATE goal SET status = 'paused', paused_reason = $reason WHERE session_id = $session_id")
                .bind(("session_id", session_id))
                .bind(("reason", reason))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn goals_resume(&self, session_id: &str, reset_budget: bool) -> Result<(), AgentError> {
        let session_id = session_id.to_string();
        block_on(async {
            if reset_budget {
                self.db
                    .query("UPDATE goal SET status = 'active', paused_reason = NONE, turns_used = 0 WHERE session_id = $session_id")
                    .bind(("session_id", session_id))
                    .await?;
            } else {
                self.db
                    .query("UPDATE goal SET status = 'active', paused_reason = NONE WHERE session_id = $session_id")
                    .bind(("session_id", session_id))
                    .await?;
            }
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    pub fn goals_save_loop_state(
        &self,
        session_id: &str,
        turns_used: u32,
        verdict: Option<&str>,
        reason: Option<&str>,
    ) -> Result<(), AgentError> {
        let session_id = session_id.to_string();
        let verdict = verdict.map(|s| s.to_string());
        let reason = reason.map(|s| s.to_string());
        block_on(async {
            self.db
                .query("UPDATE goal SET turns_used = $turns, last_verdict = $verdict, last_reason = $reason WHERE session_id = $session_id")
                .bind(("session_id", session_id))
                .bind(("turns", turns_used))
                .bind(("verdict", verdict))
                .bind(("reason", reason))
                .await?;
            Ok(())
        })
        .map_err(|e: surrealdb::Error| AgentError::Database(e.to_string()))
    }

    // ── FTS utilities ───────────────────────────────────────────────────

    pub fn escape_fts5_query(query: &str) -> String {
        query.replace('-', " ").replace('"', "\\\"").replace('*', "\\*")
    }
}

// ── Helper types ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
struct MessageRow {
    session_id: String,
    role: String,
    content: String,
    created_at: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
struct GoalRow {
    session_id: String,
    goal_text: String,
    subgoals: Vec<SubGoalRow>,
    status: String,
    turns_used: u32,
    max_turns: u32,
    paused_reason: Option<String>,
    last_verdict: Option<String>,
    last_reason: Option<String>,
    consecutive_parse_failures: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, surrealdb::types::SurrealValue)]
#[surreal(crate = "surrealdb::types")]
struct SubGoalRow {
    id: u64,
    text: String,
    done: bool,
}

// ── Runtime blocking helper ────────────────────────────────────────────

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(fut)
    })
}

// ── Tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_in_memory() {
        let db = SessionDb::open_in_memory().expect("open in-memory db");
        assert!(db.get_session("test-id").expect("get").is_none());
    }

    #[test]
    fn test_save_and_get_session() {
        let db = SessionDb::open_in_memory().expect("db");
        let session = SessionRecord {
            id: "test-session".to_string(),
            source: "cli".to_string(),
            user_id: None,
            model: Some("test-model".to_string()),
            system_prompt: None,
            parent_session_id: None,
            started_at: 0.0,
            ended_at: None,
            end_reason: None,
            message_count: 0,
            tool_call_count: 0,
            input_tokens: 0,
            output_tokens: 0,
            cache_read_tokens: 0,
            cache_write_tokens: 0,
            reasoning_tokens: 0,
            estimated_cost_usd: None,
            title: Some("Test Session".to_string()),
            handoff_state: None,
            handoff_platform: None,
            handoff_error: None,
        };

        db.save_session(&session).expect("save");
        let retrieved = db.get_session("test-session").expect("get");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, "test-session");
    }

    #[test]
    fn test_escape_fts5_query() {
        let escaped = SessionDb::escape_fts5_query("hello-world AND test");
        assert_eq!(escaped, "hello world AND test");
    }
}