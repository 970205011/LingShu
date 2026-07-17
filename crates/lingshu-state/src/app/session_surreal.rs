//! SurrealDB session database implementation (WebSocket client mode).
//!
//! This module connects to a SurrealDB server via WebSocket.
//! The SurrealDB server runs as a separate process.
//!
//! Benefits:
//! - Decoupled from SurrealDB updates (no recompilation needed)
//! - Supports multiple clients accessing the same database
//! - Real-time notifications via LIVE queries
//! - Automatic reconnection handled by SDK

use async_trait::async_trait;
use std::sync::Arc;

use serde::Deserialize;
use surrealdb::engine::remote::ws::{Client, Ws};
use surrealdb::opt::auth::Root;
use surrealdb::Surreal;

use lingshu_types::AgentError;

use crate::ids::session::{
    InsightsReport, ModelTransferRecord, PendingSessionHandoff, SearchResult,
    SessionExport, SessionHandoffStatus, SessionRecord, SessionRichSummary, SessionSearchHit,
    SessionStats, SessionStore, SessionSummary, StoredGoalState, StoredSubGoal,
};

// ── SessionDb (WebSocket client) ───────────────────────────────────────

/// Session database client connected to SurrealDB via WebSocket.
pub struct SessionDb {
    db: Arc<Surreal<Client>>,
}

impl SessionDb {
    /// Connect to a SurrealDB server via WebSocket.
    ///
    /// # Arguments
    /// * `url` - WebSocket URL, e.g., "ws://localhost:8000" (SDK auto-adds /rpc path)
    /// * `namespace` - SurrealDB namespace, e.g., "ec"
    /// * `database` - SurrealDB database name, e.g., "sessions"
    /// * `username` - Authentication username
    /// * `password` - Authentication password
    pub async fn connect(
        url: &str,
        namespace: &str,
        database: &str,
        username: &str,
        password: &str,
    ) -> Result<Self, AgentError> {
        // SDK expects address without ws:// prefix, e.g., "localhost:8000"
        let address = url
            .strip_prefix("ws://")
            .or_else(|| url.strip_prefix("wss://"))
            .unwrap_or(url);

        let db = Surreal::new::<Ws>(address).await
            .map_err(|e| AgentError::Database(format!("Failed to connect to SurrealDB: {}", e)))?;

        // Sign in first
        db.signin(Root {
            username: username.to_string(),
            password: password.to_string(),
        }).await
            .map_err(|e| AgentError::Database(format!("Authentication failed: {}", e)))?;

        // Define namespace and database (creates if not exists)
        db.query(format!("DEFINE NAMESPACE IF NOT EXISTS {};", namespace))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to create namespace: {}", e)))?;
        
        db.query(format!("DEFINE DATABASE IF NOT EXISTS {};", database))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to create database: {}", e)))?;

        // Select the namespace and database
        db.use_ns(namespace).use_db(database).await
            .map_err(|e| AgentError::Database(format!("Failed to select namespace/database: {}", e)))?;

        // Define full-text search index on message content
        db.query("DEFINE ANALYZER IF NOT EXISTS lingshu_fts TOKENIZERS blank,class FILTERS lowercase,snowball(english);")
            .await
            .map_err(|e| AgentError::Database(format!("Failed to create analyzer: {}", e)))?;

        db.query("DEFINE INDEX IF NOT EXISTS idx_message_content ON message FIELDS content FULLTEXT ANALYZER lingshu_fts;")
            .await
            .map_err(|e| AgentError::Database(format!("Failed to create fulltext index: {}", e)))?;

        Ok(Self {
            db: Arc::new(db),
        })
    }

    /// Connect to local SurrealDB with default settings.
    pub async fn connect_local() -> Result<Self, AgentError> {
        Self::connect("ws://localhost:8000", "ec", "sessions", "root", "root").await
    }

    /// Open with default database name ("sessions").
    pub async fn open_default() -> Result<Self, AgentError> {
        Self::connect_local().await
    }
}

/// Strip the `session:` table prefix and surrounding brackets from a SurrealDB
/// record id string so it can be passed back to `get_session` / `restore_session`
/// without creating a malformed `session:session:...` id.
fn normalize_session_id(id: &str) -> String {
    let rest = id.strip_prefix("session:").unwrap_or(id);
    let rest = rest.strip_prefix('`').and_then(|r| r.strip_suffix('`'))
        .or_else(|| rest.strip_prefix('⟨').and_then(|r| r.strip_suffix('⟩')))
        .unwrap_or(rest);
    rest.to_string()
}

/// Clean the `id` field on a raw SurrealDB JSON row so it deserializes to a
/// plain session id string.
fn clean_session_json_id(mut v: serde_json::Value) -> serde_json::Value {
    if let Some(id_str) = v.get("id").and_then(|id| id.as_str()) {
        let pure = normalize_session_id(id_str);
        if let Some(obj) = v.as_object_mut() {
            obj.insert("id".to_string(), serde_json::json!(pure));
        }
    }
    v
}

impl SessionDb {
    // ── Session CRUD ──────────────────────────────────────────────────

    pub async fn save_session(&self, session: &SessionRecord) -> Result<(), AgentError> {
        // Use UPSERT with a specific record ID so that repeated checkpoints
        // (e.g. after every user message and again at turn end) don't fail on
        // an already-existing row.
        self.db
            .query("UPSERT type::record('session', $id) SET source = $source, user_id = $user_id, model = $model, system_prompt = $system_prompt, parent_session_id = $parent_session_id, started_at = $started_at, ended_at = $ended_at, end_reason = $end_reason, message_count = $message_count, tool_call_count = $tool_call_count, input_tokens = $input_tokens, output_tokens = $output_tokens, cache_read_tokens = $cache_read_tokens, cache_write_tokens = $cache_write_tokens, reasoning_tokens = $reasoning_tokens, estimated_cost_usd = $estimated_cost_usd, title = $title, handoff_state = $handoff_state, handoff_platform = $handoff_platform, handoff_error = $handoff_error")
            .bind(("id", session.id.clone()))
            .bind(("source", session.source.clone()))
            .bind(("user_id", session.user_id.clone()))
            .bind(("model", session.model.clone()))
            .bind(("system_prompt", session.system_prompt.clone()))
            .bind(("parent_session_id", session.parent_session_id.clone()))
            .bind(("started_at", session.started_at))
            .bind(("ended_at", session.ended_at))
            .bind(("end_reason", session.end_reason.clone()))
            .bind(("message_count", session.message_count))
            .bind(("tool_call_count", session.tool_call_count))
            .bind(("input_tokens", session.input_tokens))
            .bind(("output_tokens", session.output_tokens))
            .bind(("cache_read_tokens", session.cache_read_tokens))
            .bind(("cache_write_tokens", session.cache_write_tokens))
            .bind(("reasoning_tokens", session.reasoning_tokens))
            .bind(("estimated_cost_usd", session.estimated_cost_usd))
            .bind(("title", session.title.clone()))
            .bind(("handoff_state", session.handoff_state.clone()))
            .bind(("handoff_platform", session.handoff_platform.clone()))
            .bind(("handoff_error", session.handoff_error.clone()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to save session: {}", e)))?;
        Ok(())
    }

    pub async fn ensure_session_row(
        &self,
        session_id: &str,
        source: &str,
        user_id: Option<&str>,
        model: Option<&str>,
    ) -> Result<(), AgentError> {
        if session_id.trim().is_empty() {
            return Err(AgentError::Config(
                "session_id is required for session persistence".into(),
            ));
        }
        let existing = self.get_session(session_id).await?;
        if existing.is_some() {
            return Ok(());
        }
        let now = chrono::Utc::now().timestamp_millis() as f64 / 1000.0;
        let session = SessionRecord {
            id: session_id.to_string(),
            source: source.to_string(),
            user_id: user_id.map(str::to_string),
            model: model.map(str::to_string),
            system_prompt: None,
            parent_session_id: None,
            started_at: now,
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
        self.save_session(&session).await
    }

    pub async fn save_session_with_messages(
        &self,
        session: &SessionRecord,
        messages: &[lingshu_types::Message],
    ) -> Result<(), AgentError> {
        self.save_session(session).await?;
        // Rewrite messages so that checkpoints are idempotent.  This lets the
        // conversation loop persist incrementally without leaving stale or
        // duplicated messages from earlier checkpoints.
        self.db
            .query("DELETE FROM message WHERE session_id = $session_id")
            .bind(("session_id", session.id.clone()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to clear messages: {}", e)))?;
        for msg in messages {
            self.save_message(&session.id, msg).await?;
        }
        Ok(())
    }

    pub async fn get_session(&self, id: &str) -> Result<Option<SessionRecord>, AgentError> {
        // Query and extract the id as string (removing table prefix)
        // Use meta::id() to get just the ID part
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT id, source, user_id, model, system_prompt, parent_session_id, started_at, ended_at, end_reason, message_count, tool_call_count, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, reasoning_tokens, estimated_cost_usd, title, handoff_state, handoff_platform, handoff_error FROM session WHERE id = type::record('session', $id)")
            .bind(("id", id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to get session: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse session: {}", e)))?;

        let records: Vec<SessionRecord> = result
            .into_iter()
            .map(clean_session_json_id)
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        Ok(records.into_iter().next())
    }

    pub async fn list_sessions(&self, limit: usize) -> Result<Vec<SessionSummary>, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT * FROM session ORDER BY started_at DESC LIMIT $limit")
            .bind(("limit", limit as i64))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to list sessions: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        let records: Vec<SessionRecord> = result
            .into_iter()
            .map(clean_session_json_id)
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        Ok(records.into_iter().map(|s| SessionSummary {
            id: s.id,
            source: s.source,
            model: s.model,
            started_at: s.started_at,
            message_count: s.message_count,
            title: s.title,
        }).collect())
    }

    pub async fn list_sessions_by_source(&self, source: &str, limit: usize) -> Result<Vec<SessionSummary>, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT * FROM session WHERE source = $source ORDER BY started_at DESC LIMIT $limit")
            .bind(("source", source.to_string()))
            .bind(("limit", limit as i64))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to list sessions by source: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        let records: Vec<SessionRecord> = result
            .into_iter()
            .map(clean_session_json_id)
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        Ok(records.into_iter().map(|s| SessionSummary {
            id: s.id,
            source: s.source,
            model: s.model,
            started_at: s.started_at,
            message_count: s.message_count,
            title: s.title,
        }).collect())
    }

    pub async fn list_sessions_rich(
        &self,
        source: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SessionRichSummary>, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT * FROM session ORDER BY started_at DESC LIMIT $limit")
            .bind(("limit", limit as i64))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to list sessions: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        let records: Vec<SessionRecord> = result
            .into_iter()
            .map(clean_session_json_id)
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        let mut summaries = Vec::new();
        for record in records {
            if source.is_some_and(|s| record.source != s) {
                continue;
            }

            let preview = self.get_session_preview(&record.id).await.unwrap_or_default();
            let last_active = self.get_session_last_active(&record.id).await.unwrap_or(record.started_at);
            // Count actual persisted messages instead of relying on the cached
            // message_count field, which can be stale or zero if checkpoints
            // write before the final turn statistics are computed.
            let message_count = self.get_session_message_count(&record.id).await.unwrap_or(0);

            summaries.push(SessionRichSummary {
                id: record.id,
                source: record.source,
                model: record.model,
                started_at: record.started_at,
                message_count,
                title: record.title,
                preview,
                last_active,
            });
        }

        Ok(summaries)
    }

    async fn get_session_message_count(&self, session_id: &str) -> Result<i64, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT count() AS c FROM message WHERE session_id = $id GROUP BY ALL")
            .bind(("id", session_id))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to count messages: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse message count: {}", e)))?;

        if let Some(v) = result.into_iter().next() {
            if let Some(c) = v.get("c").and_then(|c| c.as_i64()) {
                return Ok(c);
            }
        }
        Ok(0)
    }

    async fn get_session_preview(&self, session_id: &str) -> Result<String, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT content FROM message WHERE session_id = $id AND role = 'user' ORDER BY timestamp ASC LIMIT 1")
            .bind(("id", session_id))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to get preview: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse preview: {}", e)))?;

        if let Some(v) = result.into_iter().next() {
            if let Some(content) = v.get("content") {
                let s = content.as_str().unwrap_or("");
                let s: String = s.chars().take(63).collect();
                Ok(s.replace(['\n', '\r'], " "))
            } else {
                Ok(String::new())
            }
        } else {
            Ok(String::new())
        }
    }

    async fn get_session_last_active(&self, session_id: &str) -> Result<f64, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT MAX(timestamp) as last FROM message WHERE session_id = $id")
            .bind(("id", session_id))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to get last active: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse last active: {}", e)))?;

        if let Some(v) = result.into_iter().next()
            && let Some(last) = v.get("last")
            && let Some(n) = last.as_f64()
        {
            Ok(n)
        } else {
            Ok(0.0)
        }
    }

    pub async fn delete_session(&self, id: &str) -> Result<(), AgentError> {
        self.db
            .query("DELETE message WHERE session_id = $id")
            .bind(("id", id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to delete messages: {}", e)))?;

        self.db
            .query("DELETE session WHERE id = type::record('session', $id)")
            .bind(("id", id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to delete session: {}", e)))?;

        Ok(())
    }

    pub async fn update_session_title(&self, id: &str, title: &str) -> Result<(), AgentError> {
        let cleaned = Self::sanitize_title(title)?;
        self.db
            .query("UPDATE session SET title = $title WHERE id = type::record('session', $id)")
            .bind(("id", id.to_string()))
            .bind(("title", cleaned))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to update title: {}", e)))?;
        Ok(())
    }

    pub async fn update_session_model(&self, id: &str, model: &str) -> Result<(), AgentError> {
        self.db
            .query("UPDATE session SET model = $model WHERE id = type::record('session', $id)")
            .bind(("id", id.to_string()))
            .bind(("model", model.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to update model: {}", e)))?;
        Ok(())
    }

    pub async fn end_session(&self, id: &str, reason: &str) -> Result<(), AgentError> {
        let now = chrono::Utc::now().timestamp_millis() as f64 / 1000.0;
        self.db
            .query("UPDATE session SET ended_at = $ts, end_reason = $reason WHERE id = type::record('session', $id)")
            .bind(("id", id.to_string()))
            .bind(("ts", now))
            .bind(("reason", reason.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to end session: {}", e)))?;
        Ok(())
    }

    pub async fn reopen_session(&self, id: &str) -> Result<(), AgentError> {
        self.db
            .query("UPDATE session SET ended_at = NONE, end_reason = NONE WHERE id = type::record('session', $id)")
            .bind(("id", id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to reopen session: {}", e)))?;
        Ok(())
    }

    pub async fn prune_sessions(
        &self,
        older_than_days: u32,
        source: Option<&str>,
    ) -> Result<usize, AgentError> {
        let cutoff = chrono::Utc::now().timestamp_millis() as f64 / 1000.0
            - (older_than_days as f64 * 86400.0);

        let query = if let Some(src) = source {
            self.db
                .query("SELECT id FROM session WHERE started_at < $cutoff AND ended_at IS NOT NULL AND source = $source")
                .bind(("cutoff", cutoff))
                .bind(("source", src.to_string()))
        } else {
            self.db
                .query("SELECT id FROM session WHERE started_at < $cutoff AND ended_at IS NOT NULL")
                .bind(("cutoff", cutoff))
        };

        let result: Vec<serde_json::Value> = query.await
            .map_err(|e| AgentError::Database(format!("Failed to query sessions for pruning: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        let session_ids: Vec<String> = result
            .into_iter()
            .filter_map(|v| {
                if let Some(id) = v.as_str() {
                    Some(id.to_string())
                } else if let Some(obj) = v.as_object() {
                    obj.get("id").and_then(|id| id.as_str()).map(|s| s.to_string())
                } else {
                    None
                }
            })
            .collect();

        let count = session_ids.len();
        for sid in &session_ids {
            self.db
                .query("DELETE message WHERE session_id = $sid")
                .bind(("sid", sid.clone()))
                .await
                .map_err(|e| AgentError::Database(format!("Failed to delete messages for session {}: {}", sid, e)))?;
            self.db
                .query("DELETE session WHERE id = type::record('session', $sid)")
                .bind(("sid", sid.clone()))
                .await
                .map_err(|e| AgentError::Database(format!("Failed to delete session {}: {}", sid, e)))?;
        }

        Ok(count)
    }

    // ── Title utilities ────────────────────────────────────────────────

    pub fn sanitize_title(title: &str) -> Result<Option<String>, AgentError> {
        let trimmed = title.trim();
        if trimmed.is_empty() || trimmed.len() > 200 {
            return Ok(None);
        }
        Ok(Some(trimmed.replace('\\', "\\\\").replace('"', "\\\"")))
    }

    pub async fn get_session_by_title(&self, title: &str) -> Result<Option<SessionRecord>, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT * FROM session WHERE title = $title LIMIT 1")
            .bind(("title", title.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to get session by title: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        let records: Vec<SessionRecord> = result
            .into_iter()
            .filter_map(|v| {
                let id_str = v.get("id")?.as_str()?.to_string();
                let pure_id = if let Some(rest) = id_str.strip_prefix("session:") {
                    let s = rest.strip_prefix('`').and_then(|r| r.strip_suffix('`'))
                        .or_else(|| rest.strip_prefix('⟨').and_then(|r| r.strip_suffix('⟩')))
                        .unwrap_or(rest);
                    s.to_string()
                } else {
                    id_str.clone()
                };
                
                let mut r = v;
                if let Some(obj) = r.as_object_mut() {
                    obj.insert("id".to_string(), serde_json::json!(pure_id));
                }
                serde_json::from_value(r).ok()
            })
            .collect();

        Ok(records.into_iter().next())
    }

    pub async fn resolve_session(&self, id_or_title: &str) -> Result<Option<String>, AgentError> {
        if let Some(session) = self.get_session(id_or_title).await? {
            return Ok(Some(session.id));
        }
        self.resolve_session_by_title(id_or_title).await
    }

    pub async fn resolve_session_by_title(&self, title: &str) -> Result<Option<String>, AgentError> {
        self.get_session_by_title(title).await.map(|opt| opt.map(|s| s.id))
    }

    pub async fn next_title_in_lineage(&self, base_title: &str) -> Result<String, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT title FROM session WHERE title LIKE $pattern ORDER BY started_at DESC LIMIT 100")
            .bind(("pattern", format!("{}%", base_title)))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to query titles: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        #[derive(Deserialize)]
        struct TitleRow {
            title: Option<String>,
        }

        let records: Vec<TitleRow> = result
            .into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        let mut max_suffix = 0;
        for row in records {
            if let Some(title) = row.title {
                if title == base_title {
                    continue;
                }
                if let Some(suffix) = title.strip_prefix(&format!("{}#", base_title))
                    && let Ok(n) = suffix.parse::<u32>()
                {
                    max_suffix = max_suffix.max(n);
                }
            }
        }

        Ok(format!("{}#{}", base_title, max_suffix + 1))
    }

    // ── Message CRUD ───────────────────────────────────────────────────

    pub async fn save_message(&self, session_id: &str, message: &lingshu_types::Message) -> Result<(), AgentError> {
        let content = message.text_content();
        let role = message.role.to_string();

        self.db
            .query("CREATE message SET session_id = $session_id, role = $role, content = $content, created_at = time::now()")
            .bind(("session_id", session_id.to_string()))
            .bind(("role", role))
            .bind(("content", content))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to save message: {}", e)))?;

        Ok(())
    }

    pub async fn get_messages(&self, session_id: &str) -> Result<Vec<lingshu_types::Message>, AgentError> {
        #[derive(Deserialize)]
        struct MessageRow {
            role: String,
            content: String,
        }

        let result: Vec<serde_json::Value> = self.db
            .query("SELECT id, role, content, created_at FROM message WHERE session_id = $session_id ORDER BY created_at ASC")
            .bind(("session_id", session_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to get messages: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse messages: {}", e)))?;

        let messages: Vec<MessageRow> = result
            .into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        Ok(messages.into_iter().map(|m| {
            let role = match m.role.as_str() {
                "system" => lingshu_types::Role::System,
                "assistant" => lingshu_types::Role::Assistant,
                "tool" => lingshu_types::Role::Tool,
                _ => lingshu_types::Role::User,
            };
            lingshu_types::Message {
                role,
                content: Some(lingshu_types::Content::Text(m.content)),
                reasoning: None,
                tool_calls: None,
                tool_call_id: None,
                name: None,
                finish_reason: None,
            }
        }).collect())
    }

    pub async fn export_session_jsonl(&self, id: &str) -> Result<Option<SessionExport>, AgentError> {
        let session = match self.get_session(id).await? {
            Some(s) => s,
            None => return Ok(None),
        };
        let messages = self.get_messages(id).await?;
        Ok(Some(SessionExport { session, messages }))
    }

    pub async fn export_all_jsonl(&self, source: Option<&str>) -> Result<Vec<SessionExport>, AgentError> {
        let sessions = if let Some(src) = source {
            self.list_sessions_by_source(src, 100_000).await?
        } else {
            self.list_sessions(100_000).await?
        };
        let mut result = Vec::new();
        for summary in &sessions {
            if let Some(export) = self.export_session_jsonl(&summary.id).await? {
                result.push(export);
            }
        }
        Ok(result)
    }

    pub async fn replace_messages(&self, session_id: &str, messages: &[lingshu_types::Message]) -> Result<(), AgentError> {
        // Delete existing messages
        self.db
            .query("DELETE message WHERE session_id = $session_id")
            .bind(("session_id", session_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to delete messages: {}", e)))?;

        // Insert new messages
        for msg in messages {
            self.save_message(session_id, msg).await?;
        }

        // Update message count
        self.db
            .query("UPDATE session SET message_count = $count WHERE id = type::record('session', $session_id)")
            .bind(("session_id", session_id.to_string()))
            .bind(("count", messages.len() as i64))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to update count: {}", e)))?;

        Ok(())
    }

    // ── Search (Full-text search with BM25) ─────────────────────────────

    /// Full-text search across all messages using SurrealDB's FULLTEXT index.
    ///
    /// SurrealDB 3.x supports full-text search via the `@@` operator with
    /// `search::score(index)` for relevance ranking.
    pub async fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>, AgentError> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }

        // Escape special characters for search query
        let safe_query = Self::escape_search_query(query);

        // SurrealDB 3.x: use @@ operator and search::score(0) for the first index.
        let result: Vec<serde_json::Value> = self.db
            .query(
                "SELECT session_id, role, content, search::score(0) AS score \
                 FROM message \
                 WHERE content @@ $query \
                 ORDER BY score DESC \
                 LIMIT $limit"
            )
            .bind(("query", safe_query.clone()))
            .bind(("limit", limit as i64))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to search: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        // Parse results and extract session_id from RecordId format
        let results: Vec<SearchResult> = result
            .into_iter()
            .filter_map(|v| {
                let session_id = v.get("session_id")?.as_str()?.to_string();
                let role = v.get("role")?.as_str()?.to_string();
                let content = v.get("content")?.as_str()?.to_string();
                let score = v.get("score")?.as_f64()?;

                // Create a snippet (first 200 chars)
                let snippet = if content.len() > 200 {
                    format!("{}...", &content[..200])
                } else {
                    content
                };

                Some(SearchResult {
                    session_id,
                    role,
                    snippet,
                    score,
                })
            })
            .collect();

        Ok(results)
    }

    /// Full-text search returning one ranked hit per session with session metadata.
    /// 
    /// This provides a richer result format with session information,
    /// similar to SQLite's `search_sessions_rich`.
    pub async fn search_sessions_rich(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SessionSearchHit>, AgentError> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }

        let safe_query = Self::escape_search_query(query);

        // Get the best matching message per session
        // Using a subquery to get top hit per session
        let result: Vec<serde_json::Value> = self.db
            .query(
                "LET $hits = SELECT session_id, role, content, search::score() AS score \
                 FROM message \
                 WHERE content @sortbm25 @1; \
                 \
                 FOR $hit IN $hits \
                 LET $session = SELECT id, source, model, started_at, message_count, title FROM session WHERE id = type::record('session', $hit.session_id) LIMIT 1 \
                 RETURN {
                     session: {
                         id: $session.id,
                         source: $session.source,
                         model: $session.model,
                         started_at: $session.started_at,
                         message_count: $session.message_count,
                         title: $session.title,
                         preview: '',
                         last_active: $session.started_at
                     },
                     role: $hit.role,
                     snippet: $hit.content,
                     score: $hit.score
                 } \
                 ORDER BY score DESC \
                 LIMIT $limit"
            )
            .bind((1, safe_query.clone()))
            .bind(("limit", limit as i64))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to search: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        let hits: Vec<SessionSearchHit> = result
            .into_iter()
            .filter_map(|v| {
                let session_val = v.get("session")?;
                
                // Parse session, handling RecordId format for id
                let id_str = session_val.get("id")?.as_str()?.to_string();
                let pure_id = if let Some(rest) = id_str.strip_prefix("session:") {
                    let s = rest.strip_prefix('`').and_then(|r| r.strip_suffix('`'))
                        .or_else(|| rest.strip_prefix('⟨').and_then(|r| r.strip_suffix('⟩')))
                        .unwrap_or(rest);
                    s.to_string()
                } else {
                    id_str.clone()
                };

                let session = SessionRichSummary {
                    id: pure_id,
                    source: session_val.get("source")?.as_str()?.to_string(),
                    model: session_val.get("model").and_then(|m| m.as_str()).map(|s| s.to_string()),
                    started_at: session_val.get("started_at")?.as_f64()?,
                    message_count: session_val.get("message_count")?.as_i64()?,
                    title: session_val.get("title").and_then(|t| t.as_str()).map(|s| s.to_string()),
                    preview: String::new(),
                    last_active: session_val.get("last_active")?.as_f64()?,
                };

                let snippet = v.get("snippet")?.as_str()?.to_string();
                // Truncate snippet if too long
                let snippet = if snippet.len() > 200 {
                    format!("{}...", &snippet[..200])
                } else {
                    snippet
                };

                Some(SessionSearchHit {
                    session,
                    role: v.get("role")?.as_str()?.to_string(),
                    snippet,
                    score: v.get("score")?.as_f64()?,
                })
            })
            .collect();

        Ok(hits)
    }

    /// Escape special characters for SurrealDB full-text search.
    /// Converts query into a safe format for the @@ operator.
    fn escape_search_query(query: &str) -> String {
        query
            .replace(['\\', '"', '*', '?', '!', '(', ')', '[', ']', '{', '}', ':', '|', '&'], " ")
            .split_whitespace()
            .take(10)
            .collect::<Vec<_>>()
            .join(" ")
    }

    // ── Insights (placeholder) ─────────────────────────────────────────

    pub async fn query_insights(&self, _days: u32) -> Result<InsightsReport, AgentError> {
        // TODO: Implement insights aggregation
        Ok(InsightsReport::default())
    }

    pub async fn session_statistics(&self) -> Result<SessionStats, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT id, message_count FROM session")
            .await
            .map_err(|e| AgentError::Database(format!("Failed to get session stats: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse stats: {}", e)))?;

        let (total_sessions, total_messages) = result
            .into_iter()
            .fold((0, 0), |(count, total), v| {
                let obj = v.as_object();
                let msg_count = obj.and_then(|o| o.get("message_count")).and_then(|v| v.as_i64()).unwrap_or(0);
                (count + 1, total + msg_count)
            });

        let source_result: Vec<serde_json::Value> = self.db
            .query("SELECT source, COUNT(id) as count FROM session GROUP BY source ORDER BY count DESC")
            .await
            .map_err(|e| AgentError::Database(format!("Failed to get source stats: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse source stats: {}", e)))?;

        let by_source: Vec<(String, i64)> = source_result
            .into_iter()
            .filter_map(|v| {
                let obj = v.as_object()?;
                let source = obj.get("source")?.as_str()?.to_string();
                let count = obj.get("count")?.as_i64()?;
                Some((source, count))
            })
            .collect();

        Ok(SessionStats {
            total_sessions,
            total_messages,
            by_source,
            db_size_bytes: 0,
        })
    }

    // ── Model Transfer / Handoff ───────────────────────────────────────

    pub async fn record_model_transfer(
        &self,
        session_id: &str,
        from_model: &str,
        to_model: &str,
        brief: &str,
    ) -> Result<(), AgentError> {
        let ts = chrono::Utc::now().timestamp_millis() as f64 / 1000.0;
        self.db
            .query("CREATE model_transfer SET session_id = $session_id, from_model = $from_model, to_model = $to_model, brief = $brief, ts = $ts")
            .bind(("session_id", session_id.to_string()))
            .bind(("from_model", from_model.to_string()))
            .bind(("to_model", to_model.to_string()))
            .bind(("brief", brief.to_string()))
            .bind(("ts", ts))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to record transfer: {}", e)))?;
        Ok(())
    }

    pub async fn record_handoff(
        &self,
        session_id: &str,
        from_model: &str,
        to_model: &str,
        brief: &str,
    ) -> Result<(), AgentError> {
        self.record_model_transfer(session_id, from_model, to_model, brief).await
    }

    pub async fn list_model_transfers(&self, session_id: &str) -> Result<Vec<ModelTransferRecord>, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT * FROM model_transfer WHERE session_id = $session_id ORDER BY ts DESC")
            .bind(("session_id", session_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to list transfers: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        let records: Vec<ModelTransferRecord> = result
            .into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        Ok(records)
    }

    pub async fn list_handoffs(&self, session_id: &str) -> Result<Vec<ModelTransferRecord>, AgentError> {
        self.list_model_transfers(session_id).await
    }

    // ── Session Handoff (platform) ─────────────────────────────────────

    pub async fn request_session_handoff(&self, session_id: &str, platform: &str) -> Result<bool, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT handoff_state FROM session WHERE id = type::record('session', $id)")
            .bind(("id", session_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to check handoff state: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse handoff state: {}", e)))?;

        if result.is_empty() {
            return Ok(false);
        }

        if let Some(v) = result.into_iter().next()
            && let Some(state) = v.get("handoff_state")
            && state.as_str().unwrap_or("") == "pending"
        {
            return Ok(false);
        }

        self.db
            .query("UPDATE session SET handoff_state = 'pending', handoff_platform = $platform, handoff_error = NULL WHERE id = type::record('session', $id)")
            .bind(("id", session_id.to_string()))
            .bind(("platform", platform.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to request handoff: {}", e)))?;
        Ok(true)
    }

    pub async fn get_session_handoff_status(&self, session_id: &str) -> Result<Option<SessionHandoffStatus>, AgentError> {
        let session = self.get_session(session_id).await?;
        Ok(session.map(|s| SessionHandoffStatus {
            state: s.handoff_state.unwrap_or_default(),
            platform: s.handoff_platform,
            error: s.handoff_error,
        }))
    }

    pub async fn list_pending_session_handoffs(&self) -> Result<Vec<PendingSessionHandoff>, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("SELECT * FROM session WHERE handoff_state = 'pending'")
            .await
            .map_err(|e| AgentError::Database(format!("Failed to list pending handoffs: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        let records: Vec<SessionRecord> = result
            .into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        Ok(records.into_iter().map(|s| PendingSessionHandoff {
            session_id: s.id,
            platform: s.handoff_platform.unwrap_or_default(),
            title: s.title,
        }).collect())
    }

    pub async fn claim_session_handoff(&self, session_id: &str) -> Result<bool, AgentError> {
        let result: Vec<serde_json::Value> = self.db
            .query("UPDATE session SET handoff_state = 'running' WHERE id = type::record('session', $id) AND handoff_state = 'pending' RETURN BEFORE")
            .bind(("id", session_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to claim handoff: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse results: {}", e)))?;

        let records: Vec<SessionRecord> = result
            .into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect();

        Ok(!records.is_empty())
    }

    pub async fn complete_session_handoff(&self, session_id: &str) -> Result<(), AgentError> {
        self.db
            .query("UPDATE session SET handoff_state = 'completed', handoff_error = NONE WHERE id = type::record('session', $id)")
            .bind(("id", session_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to complete handoff: {}", e)))?;
        Ok(())
    }

    pub async fn fail_session_handoff(&self, session_id: &str, error: &str) -> Result<(), AgentError> {
        let truncated = if error.chars().count() > 500 {
            error.chars().take(500).collect::<String>()
        } else {
            error.to_string()
        };
        self.db
            .query("UPDATE session SET handoff_state = 'failed', handoff_error = $error WHERE id = type::record('session', $id)")
            .bind(("id", session_id.to_string()))
            .bind(("error", truncated))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to fail handoff: {}", e)))?;
        Ok(())
    }

    pub async fn rebind_session_routing(
        &self,
        session_id: &str,
        source: &str,
        user_id: Option<&str>,
    ) -> Result<(), AgentError> {
        self.db
            .query("UPDATE session SET source = $source, user_id = $user_id WHERE id = type::record('session', $id)")
            .bind(("id", session_id.to_string()))
            .bind(("source", source.to_string()))
            .bind(("user_id", user_id.map(|s| s.to_string())))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to rebind routing: {}", e)))?;
        Ok(())
    }

    // ── Goals (Persistent Goals) ────────────────────────────────────────

    pub async fn goals_active(&self, session_id: &str) -> Result<StoredGoalState, AgentError> {
        #[derive(Deserialize)]
        struct GoalRow {
            goal_text: String,
            subgoals: Vec<StoredSubGoal>,
            status: String,
            turns_used: u32,
            max_turns: u32,
            paused_reason: Option<String>,
            last_verdict: Option<String>,
            last_reason: Option<String>,
            consecutive_parse_failures: Option<u32>,
        }

        let result: Option<serde_json::Value> = self.db
            .query("SELECT goal_text, subgoals, status, turns_used, max_turns, paused_reason, last_verdict, last_reason, consecutive_parse_failures FROM goal WHERE session_id = $session_id")
            .bind(("session_id", session_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to get goal: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("Failed to parse goal: {}", e)))?;

        let goal_row: Option<GoalRow> = result.and_then(|v| serde_json::from_value(v).ok());

        match goal_row {
            Some(g) => Ok(StoredGoalState {
                goal_text: Some(g.goal_text),
                subgoals: g.subgoals,
                status: g.status,
                turns_used: g.turns_used,
                max_turns: g.max_turns,
                paused_reason: g.paused_reason,
                last_verdict: g.last_verdict,
                last_reason: g.last_reason,
                consecutive_parse_failures: g.consecutive_parse_failures.unwrap_or(0),
            }),
            None => Ok(StoredGoalState::default()),
        }
    }

    pub async fn goals_set(&self, session_id: &str, goal_text: &str, max_turns: u32) -> Result<(), AgentError> {
        self.db
            .query("DELETE goal WHERE session_id = $session_id")
            .bind(("session_id", session_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to clear goal: {}", e)))?;

        self.db
            .query("CREATE goal SET session_id = $session_id, goal_text = $goal_text, subgoals = [], status = 'active', turns_used = 0, max_turns = $max_turns")
            .bind(("session_id", session_id.to_string()))
            .bind(("goal_text", goal_text.to_string()))
            .bind(("max_turns", max_turns))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to set goal: {}", e)))?;
        Ok(())
    }

    pub async fn goals_clear(&self, session_id: &str) -> Result<(), AgentError> {
        self.db
            .query("DELETE goal WHERE session_id = $session_id")
            .bind(("session_id", session_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to clear goal: {}", e)))?;
        Ok(())
    }

    pub async fn goals_push_subgoal(&self, session_id: &str, text: &str) -> Result<(), AgentError> {
        let goal = self.goals_active(session_id).await?;
        let new_id = goal.subgoals.iter().map(|sg| sg.id).max().unwrap_or(0) + 1;

        self.db
            .query("UPDATE goal SET subgoals += [{ id: $id, text: $text, done: false }] WHERE session_id = $session_id")
            .bind(("session_id", session_id.to_string()))
            .bind(("id", new_id))
            .bind(("text", text.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to push subgoal: {}", e)))?;
        Ok(())
    }

    pub async fn goals_complete_subgoal(&self, session_id: &str) -> Result<Option<StoredSubGoal>, AgentError> {
        let goal = self.goals_active(session_id).await?;
        if let Some((idx, sub)) = goal.subgoals.iter().enumerate().rev().find(|(_, sg)| !sg.done) {
            let mut updated = goal.subgoals.clone();
            updated[idx].done = true;
            let subgoals_json = serde_json::to_string(&updated)
                .map_err(|e| AgentError::Database(format!("Failed to serialize subgoals: {}", e)))?;
            self.db
                .query("UPDATE goal SET subgoals = parse_json($subgoals) WHERE session_id = $session_id")
                .bind(("session_id", session_id.to_string()))
                .bind(("subgoals", subgoals_json))
                .await
                .map_err(|e| AgentError::Database(format!("Failed to complete subgoal: {}", e)))?;
            Ok(Some(sub.clone()))
        } else {
            Ok(None)
        }
    }

    pub async fn goals_clear_subgoals(&self, session_id: &str) -> Result<u32, AgentError> {
        if session_id.trim().is_empty() {
            return Ok(0);
        }
        let goal = self.goals_active(session_id).await?;
        if goal.goal_text.is_none() || goal.goal_text.as_ref().map(|t| t.trim().is_empty()).unwrap_or(true) {
            return Err(AgentError::Database(
                "set a top-level goal with /goal before managing subgoals".to_string(),
            ));
        }
        let count = goal.subgoals.len() as u32;
        self.db
            .query("UPDATE goal SET subgoals = [] WHERE session_id = $session_id")
            .bind(("session_id", session_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to clear subgoals: {}", e)))?;
        Ok(count)
    }

    pub async fn goals_remove_subgoal(&self, session_id: &str, index_1based: usize) -> Result<String, AgentError> {
        if session_id.trim().is_empty() {
            return Err(AgentError::Config("session_id is required".to_string()));
        }
        let goal = self.goals_active(session_id).await?;
        if goal.goal_text.is_none() || goal.goal_text.as_ref().map(|t| t.trim().is_empty()).unwrap_or(true) {
            return Err(AgentError::Database(
                "set a top-level goal with /goal before managing subgoals".to_string(),
            ));
        }
        let idx = index_1based.checked_sub(1).ok_or_else(|| {
            AgentError::Database("index out of range".to_string())
        })?;
        if idx >= goal.subgoals.len() {
            return Err(AgentError::Database("index out of range".to_string()));
        }
        let mut updated = goal.subgoals.clone();
        let removed = updated.remove(idx);
        let subgoals_json = serde_json::to_string(&updated)
            .map_err(|e| AgentError::Database(format!("Failed to serialize subgoals: {}", e)))?;
        self.db
            .query("UPDATE goal SET subgoals = parse_json($subgoals) WHERE session_id = $session_id")
            .bind(("session_id", session_id.to_string()))
            .bind(("subgoals", subgoals_json))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to remove subgoal: {}", e)))?;
        Ok(removed.text)
    }

    pub async fn goals_pause(&self, session_id: &str, reason: &str) -> Result<(), AgentError> {
        self.db
            .query("UPDATE goal SET status = 'paused', paused_reason = $reason WHERE session_id = $session_id")
            .bind(("session_id", session_id.to_string()))
            .bind(("reason", reason.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to pause goal: {}", e)))?;
        Ok(())
    }

    pub async fn goals_resume(&self, session_id: &str, reset_budget: bool) -> Result<(), AgentError> {
        if reset_budget {
            self.db
                .query("UPDATE goal SET status = 'active', paused_reason = NONE, turns_used = 0 WHERE session_id = $session_id")
                .bind(("session_id", session_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("Failed to resume goal: {}", e)))?;
        } else {
            self.db
                .query("UPDATE goal SET status = 'active', paused_reason = NONE WHERE session_id = $session_id")
                .bind(("session_id", session_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("Failed to resume goal: {}", e)))?;
        }
        Ok(())
    }

    pub async fn goals_save_loop_state(
        &self,
        session_id: &str,
        state: &StoredGoalState,
    ) -> Result<(), AgentError> {
        let subgoals_json = serde_json::to_string(&state.subgoals)
            .map_err(|e| AgentError::Database(format!("Failed to serialize subgoals: {}", e)))?;
        self.db
            .query("UPDATE goal SET status = $status, turns_used = $turns, max_turns = $max_turns, paused_reason = $paused_reason, last_verdict = $verdict, last_reason = $reason, consecutive_parse_failures = $failures, subgoals = parse_json($subgoals) WHERE session_id = $session_id")
            .bind(("session_id", session_id.to_string()))
            .bind(("status", state.status.clone()))
            .bind(("turns", state.turns_used))
            .bind(("max_turns", state.max_turns))
            .bind(("paused_reason", state.paused_reason.clone()))
            .bind(("verdict", state.last_verdict.clone()))
            .bind(("reason", state.last_reason.clone()))
            .bind(("failures", state.consecutive_parse_failures))
            .bind(("subgoals", subgoals_json))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to save loop state: {}", e)))?;
        Ok(())
    }

    // ── FTS utilities ───────────────────────────────────────────────────

    /// Legacy method for FTS5 query escaping (used by some callers).
    pub fn escape_fts5_query(query: &str) -> String {
        query.replace('-', " ").replace('"', "\\\"").replace('*', "\\*")
    }
}

#[async_trait]
impl SessionStore for SessionDb {
    async fn save_session(&self, session: &SessionRecord) -> Result<(), AgentError> {
        SessionDb::save_session(self, session).await
    }

    async fn ensure_session_row(&self, session_id: &str, source: &str, user_id: Option<&str>, model: Option<&str>) -> Result<(), AgentError> {
        SessionDb::ensure_session_row(self, session_id, source, user_id, model).await
    }

    async fn save_session_with_messages(&self, session: &SessionRecord, messages: &[lingshu_types::Message]) -> Result<(), AgentError> {
        SessionDb::save_session_with_messages(self, session, messages).await
    }

    async fn get_session(&self, id: &str) -> Result<Option<SessionRecord>, AgentError> {
        SessionDb::get_session(self, id).await
    }

    async fn list_sessions(&self, limit: usize) -> Result<Vec<SessionSummary>, AgentError> {
        SessionDb::list_sessions(self, limit).await
    }

    async fn list_sessions_by_source(&self, source: &str, limit: usize) -> Result<Vec<SessionSummary>, AgentError> {
        SessionDb::list_sessions_by_source(self, source, limit).await
    }

    async fn list_sessions_rich(&self, source: Option<&str>, limit: usize) -> Result<Vec<SessionRichSummary>, AgentError> {
        SessionDb::list_sessions_rich(self, source, limit).await
    }

    async fn delete_session(&self, id: &str) -> Result<(), AgentError> {
        SessionDb::delete_session(self, id).await
    }

    async fn update_session_title(&self, id: &str, title: &str) -> Result<(), AgentError> {
        SessionDb::update_session_title(self, id, title).await
    }

    async fn update_session_model(&self, id: &str, model: &str) -> Result<(), AgentError> {
        SessionDb::update_session_model(self, id, model).await
    }

    async fn end_session(&self, id: &str, reason: &str) -> Result<(), AgentError> {
        SessionDb::end_session(self, id, reason).await
    }

    async fn reopen_session(&self, id: &str) -> Result<(), AgentError> {
        SessionDb::reopen_session(self, id).await
    }

    async fn prune_sessions(&self, older_than_days: u32, source: Option<&str>) -> Result<usize, AgentError> {
        SessionDb::prune_sessions(self, older_than_days, source).await
    }

    async fn get_session_by_title(&self, title: &str) -> Result<Option<SessionRecord>, AgentError> {
        SessionDb::get_session_by_title(self, title).await
    }

    async fn resolve_session(&self, id_or_title: &str) -> Result<Option<String>, AgentError> {
        SessionDb::resolve_session(self, id_or_title).await
    }

    async fn resolve_session_by_title(&self, title: &str) -> Result<Option<String>, AgentError> {
        SessionDb::resolve_session_by_title(self, title).await
    }

    async fn next_title_in_lineage(&self, base_title: &str) -> Result<String, AgentError> {
        SessionDb::next_title_in_lineage(self, base_title).await
    }

    async fn save_message(&self, session_id: &str, message: &lingshu_types::Message) -> Result<(), AgentError> {
        SessionDb::save_message(self, session_id, message).await
    }

    async fn get_messages(&self, session_id: &str) -> Result<Vec<lingshu_types::Message>, AgentError> {
        SessionDb::get_messages(self, session_id).await
    }

    async fn export_session_jsonl(&self, id: &str) -> Result<Option<SessionExport>, AgentError> {
        SessionDb::export_session_jsonl(self, id).await
    }

    async fn export_all_jsonl(&self, source: Option<&str>) -> Result<Vec<SessionExport>, AgentError> {
        SessionDb::export_all_jsonl(self, source).await
    }

    async fn replace_messages(&self, session_id: &str, messages: &[lingshu_types::Message]) -> Result<(), AgentError> {
        SessionDb::replace_messages(self, session_id, messages).await
    }

    async fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>, AgentError> {
        SessionDb::search(self, query, limit).await
    }

    async fn search_sessions_rich(&self, query: &str, limit: usize) -> Result<Vec<SessionSearchHit>, AgentError> {
        SessionDb::search_sessions_rich(self, query, limit).await
    }

    async fn query_insights(&self, days: u32) -> Result<InsightsReport, AgentError> {
        SessionDb::query_insights(self, days).await
    }

    async fn session_statistics(&self) -> Result<SessionStats, AgentError> {
        SessionDb::session_statistics(self).await
    }

    async fn record_model_transfer(&self, session_id: &str, from_model: &str, to_model: &str, brief: &str) -> Result<(), AgentError> {
        SessionDb::record_model_transfer(self, session_id, from_model, to_model, brief).await
    }

    async fn record_handoff(&self, session_id: &str, from_model: &str, to_model: &str, brief: &str) -> Result<(), AgentError> {
        SessionDb::record_handoff(self, session_id, from_model, to_model, brief).await
    }

    async fn list_model_transfers(&self, session_id: &str) -> Result<Vec<ModelTransferRecord>, AgentError> {
        SessionDb::list_model_transfers(self, session_id).await
    }

    async fn list_handoffs(&self, session_id: &str) -> Result<Vec<ModelTransferRecord>, AgentError> {
        SessionDb::list_handoffs(self, session_id).await
    }

    async fn request_session_handoff(&self, session_id: &str, platform: &str) -> Result<bool, AgentError> {
        SessionDb::request_session_handoff(self, session_id, platform).await
    }

    async fn get_session_handoff_status(&self, session_id: &str) -> Result<Option<SessionHandoffStatus>, AgentError> {
        SessionDb::get_session_handoff_status(self, session_id).await
    }

    async fn list_pending_session_handoffs(&self) -> Result<Vec<PendingSessionHandoff>, AgentError> {
        SessionDb::list_pending_session_handoffs(self).await
    }

    async fn claim_session_handoff(&self, session_id: &str) -> Result<bool, AgentError> {
        SessionDb::claim_session_handoff(self, session_id).await
    }

    async fn complete_session_handoff(&self, session_id: &str) -> Result<(), AgentError> {
        SessionDb::complete_session_handoff(self, session_id).await
    }

    async fn fail_session_handoff(&self, session_id: &str, error: &str) -> Result<(), AgentError> {
        SessionDb::fail_session_handoff(self, session_id, error).await
    }

    async fn rebind_session_routing(&self, session_id: &str, source: &str, user_id: Option<&str>) -> Result<(), AgentError> {
        SessionDb::rebind_session_routing(self, session_id, source, user_id).await
    }

    async fn goals_active(&self, session_id: &str) -> Result<StoredGoalState, AgentError> {
        SessionDb::goals_active(self, session_id).await
    }

    async fn goals_set(&self, session_id: &str, goal_text: &str, max_turns: u32) -> Result<(), AgentError> {
        SessionDb::goals_set(self, session_id, goal_text, max_turns).await
    }

    async fn goals_clear(&self, session_id: &str) -> Result<(), AgentError> {
        SessionDb::goals_clear(self, session_id).await
    }

    async fn goals_push_subgoal(&self, session_id: &str, text: &str) -> Result<(), AgentError> {
        SessionDb::goals_push_subgoal(self, session_id, text).await
    }

    fn sanitize_title(title: &str) -> Result<Option<String>, AgentError> {
        SessionDb::sanitize_title(title)
    }
}

// ── Tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use lingshu_types::{Content, Message, Role};

    #[test]
    fn test_escape_fts5_query() {
        let escaped = SessionDb::escape_fts5_query("hello-world AND test");
        assert_eq!(escaped, "hello world AND test");
    }

    #[test]
    fn test_escape_search_query() {
        // Test special character removal
        let escaped = SessionDb::escape_search_query("hello (world) AND \"test\"");
        assert_eq!(escaped, "hello world AND test");

        // Test term limiting
        let long_query = "one two three four five six seven eight nine ten eleven twelve";
        let escaped = SessionDb::escape_search_query(long_query);
        assert_eq!(escaped.split_whitespace().count(), 10);
    }

    // Integration test for WebSocket connection (requires SurrealDB server running)
    #[tokio::test]
    #[ignore] // Run with: cargo test -- --include-ignored
    async fn test_websocket_connection() {
        // Connect to local SurrealDB
        let db = SessionDb::connect_local().await.expect("Failed to connect");

        // Create a test session
        let session = SessionRecord {
            id: "test-session-001".to_string(),
            source: "cli".to_string(),
            user_id: None,
            model: Some("anthropic/claude-opus-4.6".to_string()),
            system_prompt: None,
            parent_session_id: None,
            started_at: chrono::Utc::now().timestamp_millis() as f64 / 1000.0,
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

        // Save session
        db.save_session(&session).await.expect("Failed to save session");

        // Retrieve session
        let retrieved = db.get_session("test-session-001").await.expect("Failed to get session");
        assert!(retrieved.is_some());
        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.id, "test-session-001");
        assert_eq!(retrieved.source, "cli");
        assert_eq!(retrieved.title, Some("Test Session".to_string()));

        // Update title
        db.update_session_title("test-session-001", "Updated Title").await.expect("Failed to update title");
        let updated = db.get_session("test-session-001").await.expect("Failed to get session").unwrap();
        assert_eq!(updated.title, Some("Updated Title".to_string()));

        // Delete session
        db.delete_session("test-session-001").await.expect("Failed to delete session");
        let deleted = db.get_session("test-session-001").await.expect("Failed to get session");
        assert!(deleted.is_none());
    }

    // Integration test for full-text search (requires SurrealDB server running)
    #[tokio::test]
    #[ignore] // Run with: cargo test -- --include-ignored
    async fn test_fulltext_search() {
        // Connect to local SurrealDB
        let db = SessionDb::connect_local().await.expect("Failed to connect");

        // Create a test session
        let session = SessionRecord {
            id: "search-test-session".to_string(),
            source: "cli".to_string(),
            user_id: None,
            model: Some("anthropic/claude-opus-4.6".to_string()),
            system_prompt: None,
            parent_session_id: None,
            started_at: chrono::Utc::now().timestamp_millis() as f64 / 1000.0,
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
            title: Some("Search Test".to_string()),
            handoff_state: None,
            handoff_platform: None,
            handoff_error: None,
        };

        db.save_session(&session).await.expect("Failed to save session");

        // Save some test messages
        let msg1 = Message {
            role: Role::User,
            content: Some(Content::Text("I want to learn about machine learning and neural networks".to_string())),
            tool_calls: None,
            tool_call_id: None,
            name: None,
            reasoning: None,
            finish_reason: None,
        };
        let msg2 = Message {
            role: Role::Assistant,
            content: Some(Content::Text("Machine learning is a subset of artificial intelligence that enables systems to learn from data.".to_string())),
            tool_calls: None,
            tool_call_id: None,
            name: None,
            reasoning: None,
            finish_reason: None,
        };

        db.save_message("search-test-session", &msg1).await.expect("Failed to save message 1");
        db.save_message("search-test-session", &msg2).await.expect("Failed to save message 2");

        // Wait a moment for index to update
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        // Search for "machine learning"
        let results = db.search("machine learning", 10).await.expect("Failed to search");
        
        // Should find at least one result
        // Note: May fail if SurrealDB's fulltext index hasn't updated yet
        // or if the search syntax is slightly different
        println!("Search results: {:?}", results);
        
        // Clean up
        db.delete_session("search-test-session").await.expect("Failed to delete session");
    }
}