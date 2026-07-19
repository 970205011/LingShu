use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use surrealdb::engine::remote::ws::Client;
use surrealdb::Surreal;
use uuid::Uuid;

use lingshu_types::AgentError;

use crate::ids::kanban::{
    KanbanDecomposeChild, KanbanEvent, KanbanNotifySub, KanbanRun, KanbanStatus,
    KanbanStore, KanbanTask, DEFAULT_FAILURE_LIMIT, KANBAN_CONFLICT_PREFIX,
};

const DEFAULT_CLAIM_TTL_SECS: i64 = 15 * 60;

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn strip_id_wrapping(rest: &str) -> &str {
    rest.strip_prefix('`').and_then(|r| r.strip_suffix('`'))
        .or_else(|| rest.strip_prefix('⟨').and_then(|r| r.strip_suffix('⟩')))
        .unwrap_or(rest)
}

fn clean_record_id(id_str: &str) -> String {
    let prefixes = ["kanban_task:", "kanban_task_comment:", "kanban_task_run:", "kanban_task_event:"];
    for prefix in prefixes {
        if let Some(rest) = id_str.strip_prefix(prefix) {
            return strip_id_wrapping(rest).to_string();
        }
    }
    id_str.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParentBlocker {
    pub id: String,
    pub title: String,
    pub status: String,
}

pub struct KanbanDb {
    db: Arc<Surreal<Client>>,
    rt: tokio::runtime::Runtime,
}

impl KanbanDb {
    pub fn connect(
        url: &str,
        namespace: &str,
        database: &str,
        username: &str,
        password: &str,
    ) -> Result<Arc<Self>, AgentError> {
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| AgentError::Database(format!("Failed to create runtime: {}", e)))?;

        let db = rt.block_on(async move {
            let address = url
                .strip_prefix("ws://")
                .or_else(|| url.strip_prefix("wss://"))
                .unwrap_or(url);

            let db = Surreal::new::<surrealdb::engine::remote::ws::Ws>(address).await
                .map_err(|e| AgentError::Database(format!("Failed to connect to SurrealDB: {}", e)))?;

            db.signin(surrealdb::opt::auth::Root {
                username: username.to_string(),
                password: password.to_string(),
            }).await
                .map_err(|e| AgentError::Database(format!("Authentication failed: {}", e)))?;

            db.use_ns(namespace).use_db(database).await
                .map_err(|e| AgentError::Database(format!("Failed to select namespace/database: {}", e)))?;

            Self::init_schema(&db).await
                .map_err(|e| AgentError::Database(format!("Failed to init schema: {}", e)))?;

            Ok::<_, AgentError>(db)
        })?;

        Ok(Arc::new(Self {
            db: Arc::new(db),
            rt,
        }))
    }

    async fn init_schema(db: &Surreal<Client>) -> Result<(), AgentError> {
        db.query("DEFINE TABLE IF NOT EXISTS kanban_task SCHEMALESS")
            .await
            .map_err(|e| AgentError::Database(format!("init schema: {}", e)))?;

        db.query("DEFINE TABLE IF NOT EXISTS kanban_task_link SCHEMALESS")
            .await
            .map_err(|e| AgentError::Database(format!("init schema: {}", e)))?;

        db.query("DEFINE TABLE IF NOT EXISTS kanban_task_event SCHEMALESS")
            .await
            .map_err(|e| AgentError::Database(format!("init schema: {}", e)))?;

        db.query("DEFINE TABLE IF NOT EXISTS kanban_task_run SCHEMALESS")
            .await
            .map_err(|e| AgentError::Database(format!("init schema: {}", e)))?;

        db.query("DEFINE TABLE IF NOT EXISTS kanban_task_comment SCHEMALESS")
            .await
            .map_err(|e| AgentError::Database(format!("init schema: {}", e)))?;

        Ok(())
    }

    pub fn connect_local() -> Result<Arc<Self>, AgentError> {
        Self::connect("ws://localhost:8000", "ec", "sessions", "root", "root")
    }

    pub fn open(_path: &std::path::Path) -> Result<Arc<Self>, AgentError> {
        Self::connect_local()
    }

    pub fn open_default(_home: Option<&std::path::Path>) -> Result<Arc<Self>, AgentError> {
        Self::open(std::path::Path::new("kanban"))
    }

    pub fn default_claim_ttl_secs(&self) -> i64 {
        DEFAULT_CLAIM_TTL_SECS
    }

    fn append_event(&self, task_id: &str, kind: &str, payload: Option<&str>) -> Result<(), AgentError> {
        let now = now_secs();
        let event_id = format!("evt-{}", &Uuid::new_v4().simple().to_string()[..12]);
        self.rt.block_on(async {
            self.db
                .query("CREATE type::record('kanban_task_event', $id) SET task_id = $task_id, kind = $kind, payload = $payload, created_at = $created_at")
                .bind(("id", event_id))
                .bind(("task_id", task_id.to_string()))
                .bind(("kind", kind.to_string()))
                .bind(("payload", payload.map(str::to_string)))
                .bind(("created_at", now))
                .await
                .map_err(|e| AgentError::Database(format!("kanban event: {}", e)))?;
            Ok::<(), AgentError>(())
        })
    }

    pub fn list_events_after(
        &self,
        since_id: i64,
        limit: usize,
    ) -> Result<(i64, Vec<KanbanEvent>), AgentError> {
        let limit = limit.clamp(1, 500);
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT * FROM kanban_task_event ORDER BY created_at ASC LIMIT $limit")
                .bind(("limit", limit as i64))
                .await
                .map_err(|e| AgentError::Database(format!("kanban events query: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban events parse: {}", e)))?;

            let mut out: Vec<KanbanEvent> = Vec::new();
            for mut v in result {
                if let Some(obj) = v.as_object_mut()
                    && let Some(id_val) = obj.get("id")
                {
                    let id_str = id_val.as_str().unwrap_or("");
                    obj.insert("id".to_string(), serde_json::json!(clean_record_id(id_str)));
                }
                if let Ok(ev) = serde_json::from_value(v) {
                    out.push(ev);
                }
            }

            let cursor = out.last().map(|e| e.created_at).unwrap_or(since_id);
            Ok((cursor, out))
        })
    }

    fn has_sticky_block(&self, task_id: &str) -> Result<bool, AgentError> {
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT kind FROM kanban_task_event WHERE task_id = $task_id AND kind IN ('blocked', 'unblocked') ORDER BY created_at DESC LIMIT 1")
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban sticky block: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban sticky block parse: {}", e)))?;

            Ok(result.first().and_then(|v| v.get("kind").and_then(|k| k.as_str())) == Some("blocked"))
        })
    }

    fn effective_failure_limit(&self, task: &KanbanTask, failure_limit: u32) -> u32 {
        task.max_retries
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(failure_limit)
    }

    fn start_run(
        &self,
        task_id: &str,
        worker_id: &str,
        claim_expires: i64,
    ) -> Result<String, AgentError> {
        let now = now_secs();
        let run_id = format!("run-{}", &Uuid::new_v4().simple().to_string()[..12]);
        self.rt.block_on(async {
            self.db
                .query("CREATE type::record('kanban_task_run', $id) SET task_id = $task_id, status = 'doing', worker_id = $worker_id, claim_expires = $claim_expires, started_at = $started_at")
                .bind(("id", run_id.clone()))
                .bind(("task_id", task_id.to_string()))
                .bind(("worker_id", worker_id.to_string()))
                .bind(("claim_expires", claim_expires))
                .bind(("started_at", now))
                .await
                .map_err(|e| AgentError::Database(format!("kanban run start: {}", e)))?;

            self.db
                .query("UPDATE kanban_task SET current_run_id = $run_id, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("run_id", run_id.clone()))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban run pointer: {}", e)))?;

            Ok(run_id)
        })
    }

    fn end_run(
        &self,
        run_id: &str,
        status: &str,
        outcome: Option<&str>,
        summary: Option<&str>,
        error: Option<&str>,
    ) -> Result<(), AgentError> {
        let now = now_secs();
        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task_run SET status = $status, outcome = $outcome, summary = $summary, error = $error, ended_at = $now, claim_expires = NULL WHERE id = type::record('kanban_task_run', $run_id)")
                .bind(("status", status.to_string()))
                .bind(("outcome", outcome.map(str::to_string)))
                .bind(("summary", summary.map(str::to_string)))
                .bind(("error", error.map(str::to_string)))
                .bind(("now", now))
                .bind(("run_id", run_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban run end: {}", e)))?;
            Ok::<(), AgentError>(())
        })
    }

    fn close_current_run(
        &self,
        task_id: &str,
        status: &str,
        outcome: Option<&str>,
        summary: Option<&str>,
        error: Option<&str>,
    ) -> Result<(), AgentError> {
        if let Some(task) = self.get_task(task_id)?
            && let Some(run_id) = task.current_run_id.clone()
        {
            self.end_run(&run_id, status, outcome, summary, error)?;
        }
        let now = now_secs();
        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET current_run_id = NULL, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban clear run: {}", e)))?;
            Ok::<(), AgentError>(())
        })
    }

    pub fn record_task_failure(
        &self,
        task_id: &str,
        error: &str,
        failure_limit: u32,
    ) -> Result<bool, AgentError> {
        let task = self
            .get_task(task_id)?
            .ok_or_else(|| AgentError::Validation(format!("unknown task {}", task_id)))?;
        let limit = self.effective_failure_limit(&task, failure_limit);
        let failures = task.consecutive_failures + 1;
        let now = now_secs();
        let tripped = failures >= limit as i32;

        self.rt.block_on(async {
            if tripped {
                self.db
                    .query("UPDATE kanban_task SET status = 'blocked', worker_id = NULL, claim_expires = NULL, consecutive_failures = $failures, last_failure_error = $error, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                    .bind(("failures", failures))
                    .bind(("error", error.to_string()))
                    .bind(("now", now))
                    .bind(("task_id", task_id.to_string()))
                    .await
                    .map_err(|e| AgentError::Database(format!("kanban failure block: {}", e)))?;
            } else {
                self.db
                    .query("UPDATE kanban_task SET status = 'todo', worker_id = NULL, claim_expires = NULL, consecutive_failures = $failures, last_failure_error = $error, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                    .bind(("failures", failures))
                    .bind(("error", error.to_string()))
                    .bind(("now", now))
                    .bind(("task_id", task_id.to_string()))
                    .await
                    .map_err(|e| AgentError::Database(format!("kanban failure release: {}", e)))?;
            }
            Ok::<(), AgentError>(())
        })?;

        if tripped {
            let payload = serde_json::json!({ "error": error }).to_string();
            self.append_event(task_id, "gave_up", Some(&payload))?;
        }

        Ok(tripped)
    }

    pub fn recompute_ready(&self, failure_limit: u32) -> Result<usize, AgentError> {
        let candidates = self.list_tasks(None, 500)?;
        let mut promoted = 0usize;

        for task in candidates {
            if !matches!(task.status.as_str(), "todo" | "blocked") {
                continue;
            }
            if task.status == "blocked" && self.has_sticky_block(&task.id)? {
                continue;
            }
            let parents = self.parent_ids(&task.id)?;
            let parents_done = parents.iter().all(|pid| {
                self.get_task(pid)
                    .ok()
                    .flatten()
                    .is_some_and(|p| p.status == "done" || p.status == "archived")
            });
            if !parents_done {
                continue;
            }
            if task.status == "blocked" {
                let limit = self.effective_failure_limit(&task, failure_limit);
                if task.consecutive_failures >= limit as i32 {
                    continue;
                }
            }

            let now = now_secs();
            let updated = self.rt.block_on(async {
                self.db
                    .query("UPDATE kanban_task SET status = 'todo', updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND status IN ('todo', 'blocked')")
                    .bind(("now", now))
                    .bind(("task_id", task.id.clone()))
                    .await
                    .map_err(|e| AgentError::Database(format!("kanban promote: {}", e)))?;
                Ok::<(), AgentError>(())
            });

            if updated.is_ok() {
                promoted += 1;
                self.append_event(&task.id, "promoted", None)?;
            }
        }

        Ok(promoted)
    }

    pub fn list_task_runs(&self, task_id: &str, limit: usize) -> Result<Vec<KanbanRun>, AgentError> {
        let limit = limit.clamp(1, 100);
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT * FROM kanban_task_run WHERE task_id = $task_id ORDER BY started_at DESC LIMIT $limit")
                .bind(("task_id", task_id.to_string()))
                .bind(("limit", limit as i64))
                .await
                .map_err(|e| AgentError::Database(format!("kanban runs query: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban runs parse: {}", e)))?;

            let mut out = Vec::new();
            for mut v in result {
                if let Some(obj) = v.as_object_mut()
                    && let Some(id_val) = obj.get("id")
                {
                    let id_str = id_val.as_str().unwrap_or("");
                    obj.insert("id".to_string(), serde_json::json!(clean_record_id(id_str)));
                }
                if let Ok(run) = serde_json::from_value(v) {
                    out.push(run);
                }
            }
            Ok(out)
        })
    }

    pub fn handle_worker_failure(
        &self,
        task_id: &str,
        worker_id: &str,
        error: &str,
        failure_limit: u32,
    ) -> Result<bool, AgentError> {
        let _ = self.close_current_run(task_id, "failed", Some("failed"), None, Some(error));
        let _ = self.release_task(task_id, Some(worker_id));
        self.record_task_failure(task_id, error, failure_limit)
    }

    pub fn requeue_rate_limited(
        &self,
        task_id: &str,
        _worker_id: &str,
        error: &str,
    ) -> Result<(), AgentError> {
        self.close_current_run(task_id, "rate_limited", Some("rate_limited"), None, Some(error))?;
        let now = now_secs();
        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET status = 'todo', worker_id = NULL, claim_expires = NULL, last_failure_error = $error, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("error", error.to_string()))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban rate limit requeue: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;
        let payload = serde_json::json!({ "error": error }).to_string();
        self.append_event(task_id, "rate_limited", Some(&payload))?;
        Ok::<(), AgentError>(())
    }

    pub fn latest_ended_run(&self, task_id: &str) -> Result<Option<KanbanRun>, AgentError> {
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT * FROM kanban_task_run WHERE task_id = $task_id AND ended_at IS NOT NULL ORDER BY ended_at DESC LIMIT 1")
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban latest run: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban latest run parse: {}", e)))?;

            if let Some(mut v) = result.into_iter().next() {
                if let Some(obj) = v.as_object_mut()
                    && let Some(id_val) = obj.get("id")
                {
                    let id_str = id_val.as_str().unwrap_or("");
                    obj.insert("id".to_string(), serde_json::json!(clean_record_id(id_str)));
                }
                return serde_json::from_value(v).map(Some).map_err(|e| AgentError::Database(format!("kanban latest run deserialize: {}", e)));
            }
            Ok(None)
        })
    }

    pub fn set_scheduled_at(&self, task_id: &str, at: Option<i64>) -> Result<(), AgentError> {
        if self.get_task(task_id)?.is_none() {
            return Err(AgentError::Validation(format!("task '{}' not found", task_id)));
        }
        let now = now_secs();
        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET scheduled_at = $at, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("at", at))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban scheduled_at: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;
        let payload = at.map(|ts| serde_json::json!({ "scheduled_at": ts }).to_string());
        self.append_event(task_id, "scheduled", payload.as_deref())?;
        Ok::<(), AgentError>(())
    }

    pub fn create_task(
        &self,
        title: &str,
        body: Option<&str>,
        priority: i32,
    ) -> Result<KanbanTask, AgentError> {
        self.create_task_with_runtime(title, body, priority, None)
    }

    pub fn create_task_with_runtime(
        &self,
        title: &str,
        body: Option<&str>,
        priority: i32,
        max_runtime_seconds: Option<i32>,
    ) -> Result<KanbanTask, AgentError> {
        self.create_task_full(title, body, priority, max_runtime_seconds, None)
    }

    pub fn create_task_with_assignee(
        &self,
        title: &str,
        body: Option<&str>,
        priority: i32,
        max_runtime_seconds: Option<i32>,
        assignee: Option<&str>,
    ) -> Result<KanbanTask, AgentError> {
        self.create_task_full(title, body, priority, max_runtime_seconds, assignee)
    }

    fn create_task_full(
        &self,
        title: &str,
        body: Option<&str>,
        priority: i32,
        max_runtime_seconds: Option<i32>,
        assignee: Option<&str>,
    ) -> Result<KanbanTask, AgentError> {
        let id = format!("kb-{}", &Uuid::new_v4().simple().to_string()[..12]);
        let now = now_secs();
        let assignee = assignee.map(str::trim).filter(|s| !s.is_empty());

        self.rt.block_on(async {
            self.db
                .query("CREATE type::record('kanban_task', $id) SET title = $title, body = $body, status = 'todo', priority = $priority, max_runtime_seconds = $max_runtime_seconds, assignee = $assignee, created_at = $now, updated_at = $now")
                .bind(("id", id.clone()))
                .bind(("title", title.trim().to_string()))
                .bind(("body", body.map(str::to_string)))
                .bind(("priority", priority))
                .bind(("max_runtime_seconds", max_runtime_seconds))
                .bind(("assignee", assignee))
                .bind(("now", now))
                .await
                .map_err(|e| AgentError::Database(format!("kanban create: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;

        self.get_task(&id)?
            .ok_or_else(|| AgentError::Validation("kanban create: row missing after insert".into()))
    }

    pub fn create_triage_task(
        &self,
        title: &str,
        body: Option<&str>,
        priority: i32,
    ) -> Result<KanbanTask, AgentError> {
        self.create_triage_task_with_assignee(title, body, priority, None)
    }

    pub fn create_triage_task_with_assignee(
        &self,
        title: &str,
        body: Option<&str>,
        priority: i32,
        assignee: Option<&str>,
    ) -> Result<KanbanTask, AgentError> {
        let id = format!("kb-{}", &Uuid::new_v4().simple().to_string()[..12]);
        let now = now_secs();
        let assignee = assignee.map(str::trim).filter(|s| !s.is_empty());

        self.rt.block_on(async {
            self.db
                .query("CREATE type::record('kanban_task', $id) SET title = $title, body = $body, status = 'triage', priority = $priority, assignee = $assignee, created_at = $now, updated_at = $now")
                .bind(("id", id.clone()))
                .bind(("title", title.trim().to_string()))
                .bind(("body", body.map(str::to_string)))
                .bind(("priority", priority))
                .bind(("assignee", assignee))
                .bind(("now", now))
                .await
                .map_err(|e| AgentError::Database(format!("kanban triage create: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;

        self.append_event(&id, "created", Some(r#"{"column":"triage"}"#))?;

        self.get_task(&id)?
            .ok_or_else(|| AgentError::Validation("kanban triage create: row missing".into()))
    }

    pub fn specify_triage_task(
        &self,
        task_id: &str,
        title: &str,
        body: Option<&str>,
        assignee: Option<&str>,
        author: Option<&str>,
    ) -> Result<bool, AgentError> {
        let Some(root) = self.get_task(task_id)? else {
            return Ok(false);
        };
        if root.status != "triage" {
            return Ok(false);
        }

        let assignee_val = if root.assignee.is_some() {
            None
        } else {
            assignee.map(str::trim).filter(|s| !s.is_empty())
        };
        let now = now_secs();

        let updated = self.rt.block_on(async {
            if let Some(a) = assignee_val {
                self.db
                    .query("UPDATE kanban_task SET title = $title, body = $body, status = 'todo', assignee = $assignee, updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND status = 'triage'")
                    .bind(("title", title.trim().to_string()))
                    .bind(("body", body.map(str::to_string)))
                    .bind(("assignee", a))
                    .bind(("now", now))
                    .bind(("task_id", task_id.to_string()))
                    .await
            } else {
                self.db
                    .query("UPDATE kanban_task SET title = $title, body = $body, status = 'todo', updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND status = 'triage'")
                    .bind(("title", title.trim().to_string()))
                    .bind(("body", body.map(str::to_string)))
                    .bind(("now", now))
                    .bind(("task_id", task_id.to_string()))
                    .await
            }
            .map_err(|e| AgentError::Database(format!("kanban specify: {}", e)))
        });

        if updated.is_err() {
            return Ok(false);
        }

        if let Some(author) = author.filter(|a| !a.trim().is_empty()) {
            let _ = self.add_comment(task_id, author, "Specified — promoted triage → todo");
        }
        self.append_event(task_id, "specified", None)?;
        let _ = self.recompute_ready(DEFAULT_FAILURE_LIMIT);
        Ok(true)
    }

    pub fn apply_default_assignee(&self, task_id: &str, assignee: &str) -> Result<bool, AgentError> {
        let assignee = assignee.trim();
        if assignee.is_empty() {
            return Ok(false);
        }
        let now = now_secs();

        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET assignee = $assignee, updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND (assignee IS NULL OR assignee = '')")
                .bind(("assignee", assignee.to_string()))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban default assignee: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;

        let payload = serde_json::json!({
            "assignee": assignee,
            "source": "kanban.default_assignee",
        }).to_string();
        self.append_event(task_id, "assigned", Some(&payload))?;
        Ok(true)
    }

    fn validate_decompose_children(children: &[KanbanDecomposeChild]) -> Result<(), AgentError> {
        if children.is_empty() {
            return Err(AgentError::Validation("decompose requires at least one child".into()));
        }
        for (idx, child) in children.iter().enumerate() {
            if child.title.trim().is_empty() {
                return Err(AgentError::Validation(format!("child[{idx}].title is required")));
            }
            for p in &child.parents {
                if *p >= children.len() {
                    return Err(AgentError::Validation(format!(
                        "child[{idx}].parents contains invalid index {}", p
                    )));
                }
                if *p == idx {
                    return Err(AgentError::Validation(format!(
                        "child[{idx}] cannot list itself as a parent"
                    )));
                }
            }
        }
        let mut in_deg = vec![0usize; children.len()];
        let mut adj = vec![Vec::new(); children.len()];
        for (idx, child) in children.iter().enumerate() {
            for p in &child.parents {
                adj[*p].push(idx);
                in_deg[idx] += 1;
            }
        }
        let mut queue: Vec<usize> = in_deg
            .iter()
            .enumerate()
            .filter_map(|(i, &d)| (d == 0).then_some(i))
            .collect();
        let mut seen = 0usize;
        while let Some(node) = queue.pop() {
            seen += 1;
            for nb in &adj[node] {
                in_deg[*nb] -= 1;
                if in_deg[*nb] == 0 {
                    queue.push(*nb);
                }
            }
        }
        if seen != children.len() {
            return Err(AgentError::Validation(
                "cyclic dependency detected in decomposed children list".into(),
            ));
        }
        Ok::<(), AgentError>(())
    }

    pub fn decompose_triage_task(
        &self,
        task_id: &str,
        root_assignee: Option<&str>,
        children: &[KanbanDecomposeChild],
        author: Option<&str>,
    ) -> Result<Option<Vec<String>>, AgentError> {
        Self::validate_decompose_children(children)?;
        let Some(root) = self.get_task(task_id)? else {
            return Ok(None);
        };
        if root.status != "triage" {
            return Ok(None);
        }

        let now = now_secs();
        let mut child_ids = Vec::with_capacity(children.len());

        for child in children {
            let new_id = format!("kb-{}", &Uuid::new_v4().simple().to_string()[..12]);
            self.rt.block_on(async {
                self.db
                    .query("CREATE type::record('kanban_task', $id) SET title = $title, body = $body, status = 'todo', priority = 0, assignee = $assignee, created_at = $now, updated_at = $now")
                    .bind(("id", new_id.clone()))
                    .bind(("title", child.title.trim().to_string()))
                    .bind(("body", child.body.as_deref().map(str::to_string)))
                    .bind(("assignee", child.assignee.as_deref().map(str::to_string)))
                    .bind(("now", now))
                    .await
                    .map_err(|e| AgentError::Database(format!("kanban decompose child: {}", e)))
            })?;
            child_ids.push(new_id);
        }

        for (idx, child) in children.iter().enumerate() {
            for p in &child.parents {
                self.rt.block_on(async {
                    self.db
                        .query("INSERT INTO kanban_task_link (parent_id, child_id) VALUES ($parent_id, $child_id)")
                    .bind(("parent_id", child_ids[*p].clone()))
                    .bind(("child_id", child_ids[idx].clone()))
                    .await
                    .map_err(|e| AgentError::Database(format!("kanban decompose link: {}", e)))
            })?;
            }
        }

        for cid in &child_ids {
            self.rt.block_on(async {
                self.db
                    .query("INSERT INTO kanban_task_link (parent_id, child_id) VALUES ($parent_id, $child_id)")
            .bind(("parent_id", cid.clone()))
            .bind(("child_id", task_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("kanban decompose root link: {}", e)))
    })?;
        }

        let root_assignee = root_assignee.map(str::trim).filter(|s| !s.is_empty());
        let updated = self.rt.block_on(async {
            if let Some(a) = root_assignee {
                self.db
                    .query("UPDATE kanban_task SET status = 'todo', assignee = $assignee, updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND status = 'triage'")
                    .bind(("assignee", a))
                    .bind(("now", now))
                    .bind(("task_id", task_id.to_string()))
                    .await
            } else {
                self.db
                    .query("UPDATE kanban_task SET status = 'todo', updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND status = 'triage'")
                    .bind(("now", now))
                    .bind(("task_id", task_id.to_string()))
                    .await
            }
            .map_err(|e| AgentError::Database(format!("kanban decompose root: {}", e)))
        });

        if updated.is_err() {
            return Ok(None);
        }

        let payload = serde_json::json!({ "child_ids": child_ids }).to_string();
        self.append_event(task_id, "decomposed", Some(&payload))?;
        let comment = format!(
            "Decomposed into {}. Root will wake when all children complete.",
            child_ids.join(", ")
        );
        let _ = self.add_comment(task_id, author.unwrap_or("decomposer"), &comment);
        let _ = self.recompute_ready(DEFAULT_FAILURE_LIMIT);
        Ok(Some(child_ids))
    }

    pub fn get_task(&self, id: &str) -> Result<Option<KanbanTask>, AgentError> {
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT * FROM kanban_task WHERE id = type::record('kanban_task', $id)")
                .bind(("id", id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban get: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban get parse: {}", e)))?;

            if let Some(mut v) = result.into_iter().next() {
                if let Some(obj) = v.as_object_mut()
                    && let Some(id_val) = obj.get("id")
                {
                    let id_str = id_val.as_str().unwrap_or("");
                    obj.insert("id".to_string(), serde_json::json!(clean_record_id(id_str)));
                }
                return serde_json::from_value(v).map(Some).map_err(|e| AgentError::Database(format!("kanban get deserialize: {}", e)));
            }
            Ok(None)
        })
    }

    pub fn list_tasks(
        &self,
        status: Option<KanbanStatus>,
        limit: usize,
    ) -> Result<Vec<KanbanTask>, AgentError> {
        let limit = limit.clamp(1, 200);
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = if let Some(s) = status {
                self.db
                    .query("SELECT * FROM kanban_task WHERE status = $status ORDER BY priority DESC, updated_at DESC LIMIT $limit")
                    .bind(("status", s.as_str().to_string()))
                    .bind(("limit", limit as i64))
                    .await
            } else {
                self.db
                    .query("SELECT * FROM kanban_task ORDER BY priority DESC, updated_at DESC LIMIT $limit")
                    .bind(("limit", limit as i64))
                    .await
            }
            .map_err(|e| AgentError::Database(format!("kanban list: {}", e)))?
            .take(0)
            .map_err(|e| AgentError::Database(format!("kanban list parse: {}", e)))?;

            let mut out = Vec::new();
            for mut v in result {
                if let Some(obj) = v.as_object_mut()
                    && let Some(id_val) = obj.get("id")
                {
                    let id_str = id_val.as_str().unwrap_or("");
                    obj.insert("id".to_string(), serde_json::json!(clean_record_id(id_str)));
                }
                if let Ok(task) = serde_json::from_value(v) {
                    out.push(task);
                }
            }
            Ok(out)
        })
    }

    pub fn claim_task(
        &self,
        task_id: &str,
        worker_id: &str,
        ttl_secs: i64,
    ) -> Result<KanbanTask, AgentError> {
        let now = now_secs();
        let expires = now + ttl_secs.max(1);

        let parents = self.parent_ids(task_id)?;
        let parents_done = parents.iter().all(|pid| {
            self.get_task(pid)
                .ok()
                .flatten()
                .is_some_and(|p| p.status == "done" || p.status == "archived")
        });

        if !parents_done {
            return Err(AgentError::Validation(format!(
                "task '{}' is not claimable (deps pending)", task_id
            )));
        }

        let task = self.get_task(task_id)?;
        if task.is_none() {
            return Err(AgentError::Validation(format!("task '{}' not found", task_id)));
        }
        let task = task.expect("task should exist");

        if task.status != "todo" {
            return Err(AgentError::Validation(format!(
                "task '{}' is not claimable (wrong status)", task_id
            )));
        }

        if let Some(scheduled) = task.scheduled_at
            && scheduled > now
        {
            return Err(AgentError::Validation(format!(
                "task '{}' is not claimable (scheduled for later)", task_id
            )));
        }

        if task.worker_id.is_some()
            && let Some(exp) = task.claim_expires
            && exp >= now
        {
            return Err(AgentError::Validation(format!(
                "task '{}' is not claimable (held by another worker)", task_id
            )));
        }

        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET status = 'doing', worker_id = $worker_id, claim_expires = $expires, updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND status = 'todo'")
                .bind(("worker_id", worker_id.to_string()))
                .bind(("expires", expires))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban claim: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;

        let _ = self.start_run(task_id, worker_id, expires);

        self.get_task(task_id)?
            .ok_or_else(|| AgentError::Validation(format!("task '{}' missing after claim", task_id)))
    }

    pub fn release_task(&self, task_id: &str, worker_id: Option<&str>) -> Result<KanbanTask, AgentError> {
        let now = now_secs();

        let result = self.get_task(task_id)?;
        if result.is_none() {
            return Err(AgentError::Validation(format!("task '{}' not found", task_id)));
        }
        let task = result.expect("task should exist");

        if let Some(w) = worker_id
            && task.worker_id.as_deref() != Some(w)
        {
            return Err(AgentError::Validation(format!(
                "task '{}' not released (worker mismatch)", task_id
            )));
        }

        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET status = 'todo', worker_id = NULL, claim_expires = NULL, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban release: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;

        self.close_current_run(task_id, "released", Some("released"), None, None)?;

        self.get_task(task_id)?
            .ok_or_else(|| AgentError::Validation(format!("task '{}' missing after release", task_id)))
    }

    pub fn complete_task(
        &self,
        task_id: &str,
        worker_id: Option<&str>,
        result: Option<&str>,
    ) -> Result<KanbanTask, AgentError> {
        let now = now_secs();

        let result_task = self.get_task(task_id)?;
        if result_task.is_none() {
            return Err(AgentError::Validation(format!("task '{}' not found", task_id)));
        }
        let task = result_task.expect("task should exist");

        if let Some(w) = worker_id
            && task.worker_id.as_deref() != Some(w) && task.worker_id.is_some()
        {
            return Err(AgentError::Validation(format!(
                "task '{}' not completed (worker mismatch)", task_id
            )));
        }

        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET status = 'done', result = $result, worker_id = NULL, claim_expires = NULL, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("result", result.map(str::to_string)))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban complete: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;

        self.close_current_run(
            task_id,
            "done",
            Some("completed"),
            result,
            None,
        )?;

        let completed_payload = result.map(|r| {
            let first_line = r.lines().next().unwrap_or(r);
            let summary: String = first_line.chars().take(400).collect();
            serde_json::json!({
                "summary": summary,
                "result_len": r.len(),
            }).to_string()
        });
        self.append_event(
            task_id,
            "completed",
            completed_payload.as_deref(),
        )?;

        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET consecutive_failures = 0, last_failure_error = NULL, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban complete reset failures: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;

        let _ = self.recompute_ready(DEFAULT_FAILURE_LIMIT);

        self.get_task(task_id)?
            .ok_or_else(|| AgentError::Validation(format!("task '{}' missing after complete", task_id)))
    }

    pub fn heartbeat_task(&self, task_id: &str, worker_id: &str, ttl_secs: i64) -> Result<(), AgentError> {
        let now = now_secs();
        let expires = now + ttl_secs.max(1);

        let result = self.get_task(task_id)?;
        if result.is_none() {
            return Err(AgentError::Validation(format!("task '{}' not found", task_id)));
        }
        let task = result.expect("task should exist");

        if task.worker_id.as_deref() != Some(worker_id) || task.status != "doing" {
            return Err(AgentError::Validation(format!(
                "heartbeat failed for task '{}' (not held by worker)", task_id
            )));
        }

        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET claim_expires = $expires, updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND worker_id = $worker_id AND status = 'doing'")
                .bind(("expires", expires))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .bind(("worker_id", worker_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban heartbeat: {}", e)))?;
            Ok::<(), AgentError>(())
        })
    }

    pub fn parent_ids(&self, task_id: &str) -> Result<Vec<String>, AgentError> {
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT parent_id FROM kanban_task_link WHERE child_id = $child_id ORDER BY parent_id")
                .bind(("child_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban parents: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban parents parse: {}", e)))?;

            let out: Vec<String> = result
                .into_iter()
                .filter_map(|v| v.get("parent_id").and_then(|p| p.as_str()).map(str::to_string))
                .collect();
            Ok(out)
        })
    }

    pub fn parents_blocking_todo(&self, task_id: &str) -> Result<Vec<ParentBlocker>, AgentError> {
        let parent_ids = self.parent_ids(task_id)?;
        let mut out = Vec::new();
        for pid in parent_ids {
            if let Some(task) = self.get_task(&pid)? {
                if task.status != "done" && task.status != "archived" {
                    out.push(ParentBlocker {
                        id: task.id,
                        title: task.title,
                        status: task.status,
                    });
                }
            }
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }

    pub fn child_ids(&self, task_id: &str) -> Result<Vec<String>, AgentError> {
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT child_id FROM kanban_task_link WHERE parent_id = $parent_id ORDER BY child_id")
                .bind(("parent_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban children: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban children parse: {}", e)))?;

            let out: Vec<String> = result
                .into_iter()
                .filter_map(|v| v.get("child_id").and_then(|p| p.as_str()).map(str::to_string))
                .collect();
            Ok(out)
        })
    }

    fn would_cycle(&self, parent_id: &str, child_id: &str) -> Result<bool, AgentError> {
        if parent_id == child_id {
            return Ok(true);
        }
        let mut seen = std::collections::HashSet::new();
        let mut stack = vec![child_id.to_string()];
        while let Some(node) = stack.pop() {
            if node == parent_id {
                return Ok(true);
            }
            if !seen.insert(node.clone()) {
                continue;
            }
            stack.extend(self.child_ids(&node)?);
        }
        Ok(false)
    }

    pub fn link_tasks(&self, parent_id: &str, child_id: &str) -> Result<(), AgentError> {
        if self.get_task(parent_id)?.is_none() || self.get_task(child_id)?.is_none() {
            return Err(AgentError::Validation(format!(
                "unknown task in link {} -> {}", parent_id, child_id
            )));
        }
        if self.would_cycle(parent_id, child_id)? {
            return Err(AgentError::Validation(format!(
                "linking {} -> {} would create a cycle", parent_id, child_id
            )));
        }

        self.rt.block_on(async {
            self.db
                .query("INSERT INTO kanban_task_link (parent_id, child_id) VALUES ($parent_id, $child_id)")
            .bind(("parent_id", parent_id.to_string()))
            .bind(("child_id", child_id.to_string()))
            .await
            .map_err(|e| AgentError::Database(format!("kanban link: {}", e)))?;
            Ok::<(), AgentError>(())
        })
    }

    pub fn list_claimable_tasks(&self, limit: usize) -> Result<Vec<KanbanTask>, AgentError> {
        let limit = limit.clamp(1, 200);
        let now = now_secs();

        let tasks = self.list_tasks(Some(KanbanStatus::Todo), limit)?;
        let mut out = Vec::new();

        for task in tasks {
            if let Some(scheduled) = task.scheduled_at
                && scheduled > now
            {
                continue;
            }

            let parents = self.parent_ids(&task.id)?;
            let parents_done = parents.iter().all(|pid| {
                self.get_task(pid)
                    .ok()
                    .flatten()
                    .is_some_and(|p| p.status == "done" || p.status == "archived")
            });

            if parents_done {
                out.push(task);
            }
        }

        out.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.updated_at.cmp(&b.updated_at)));
        Ok(out.into_iter().take(limit).collect())
    }

    pub fn count_doing_tasks(&self) -> Result<usize, AgentError> {
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT COUNT() as cnt FROM kanban_task WHERE status = 'doing'")
                .await
                .map_err(|e| AgentError::Database(format!("kanban doing count: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban doing count parse: {}", e)))?;

            Ok(result.first()
                .and_then(|v| v.get("cnt"))
                .and_then(|c| c.as_i64())
                .map(|n| n as usize)
                .unwrap_or(0))
        })
    }

    pub fn count_doing_by_assignee(&self) -> Result<std::collections::HashMap<String, usize>, AgentError> {
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT assignee, COUNT() as cnt FROM kanban_task WHERE status = 'doing' AND assignee IS NOT NULL GROUP BY assignee")
                .await
                .map_err(|e| AgentError::Database(format!("kanban doing-by-assignee: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban doing-by-assignee parse: {}", e)))?;

            let mut out = std::collections::HashMap::new();
            for v in result {
                if let (Some(assignee), Some(cnt)) = (v.get("assignee").and_then(|a| a.as_str()), v.get("cnt").and_then(|c| c.as_i64())) {
                    out.insert(assignee.to_string(), cnt as usize);
                }
            }
            Ok(out)
        })
    }

    pub fn archive_task(&self, task_id: &str) -> Result<KanbanTask, AgentError> {
        let task = self
            .get_task(task_id)?
            .ok_or_else(|| AgentError::Validation(format!("task '{}' not found", task_id)))?;

        if task.status == "archived" {
            return Ok(task);
        }

        if task.status == "doing" {
            self.close_current_run(
                task_id,
                "reclaimed",
                Some("reclaimed"),
                Some("task archived with run still active"),
                None,
            )?;
        }

        let now = now_secs();
        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET status = 'archived', worker_id = NULL, claim_expires = NULL, updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND status != 'archived'")
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban archive: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;

        self.append_event(task_id, "archived", None)?;
        let _ = self.recompute_ready(DEFAULT_FAILURE_LIMIT);

        self.get_task(task_id)?
            .ok_or_else(|| AgentError::Validation(format!("task '{}' missing after archive", task_id)))
    }

    pub fn delete_task(&self, task_id: &str) -> Result<bool, AgentError> {
        if self.get_task(task_id)?.is_none() {
            return Ok(false);
        }

        self.rt.block_on(async {
            self.db
                .query("DELETE kanban_task_link WHERE parent_id = $task_id OR child_id = $task_id")
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban delete links: {}", e)))?;

            self.db
                .query("DELETE kanban_task_comment WHERE task_id = $task_id")
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban delete comments: {}", e)))?;

            self.db
                .query("DELETE kanban_task_event WHERE task_id = $task_id")
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban delete events: {}", e)))?;

            self.db
                .query("DELETE kanban_task_run WHERE task_id = $task_id")
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban delete runs: {}", e)))?;

            self.db
                .query("DELETE kanban_notify_sub WHERE task_id = $task_id")
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban delete subs: {}", e)))?;

            self.db
                .query("DELETE kanban_task WHERE id = type::record('kanban_task', $task_id)")
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban delete task: {}", e)))?;

            Ok::<(), AgentError>(())
        })?;

        let _ = self.recompute_ready(DEFAULT_FAILURE_LIMIT);
        Ok(true)
    }

    pub fn reclaim_stale_claims(&self) -> Result<usize, AgentError> {
        self.reclaim_stale_claims_with_limit(DEFAULT_FAILURE_LIMIT)
    }

    pub fn reclaim_stale_claims_with_limit(&self, failure_limit: u32) -> Result<usize, AgentError> {
        let now = now_secs();

        let stale: Vec<(String, Option<String>, Option<String>)> = {
            let tasks = self.list_tasks(Some(KanbanStatus::Doing), 200)?;
            tasks.into_iter()
                .filter(|t| t.claim_expires.is_some_and(|exp| exp < now))
                .map(|t| (t.id, t.worker_id, t.current_run_id))
                .collect()
        };

        let mut reclaimed = 0usize;
        for (task_id, worker_id, run_id) in stale {
            if let Some(rid) = run_id {
                let _ = self.end_run(&rid, "reclaimed", Some("reclaimed"), Some("stale claim"), None);
            }

            self.rt.block_on(async {
                self.db
                    .query("UPDATE kanban_task SET status = 'todo', worker_id = NULL, claim_expires = NULL, current_run_id = NULL, updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND status = 'doing'")
                    .bind(("now", now))
                    .bind(("task_id", task_id.clone()))
                    .await
                    .map_err(|e| AgentError::Database(format!("kanban reclaim: {}", e)))
            })?;

            let wid = worker_id.as_deref().unwrap_or("unknown");
            let _ = self.record_task_failure(&task_id, &format!("stale claim (worker {})", wid), failure_limit);
            reclaimed += 1;
        }

        Ok(reclaimed)
    }

    pub fn enforce_max_runtime(&self, failure_limit: u32) -> Result<usize, AgentError> {
        self.enforce_max_runtime_with(failure_limit, |_: &str| {})
    }

    pub fn enforce_max_runtime_with<F>(
        &self,
        failure_limit: u32,
        mut on_overdue: F,
    ) -> Result<usize, AgentError>
    where
        F: FnMut(&str),
    {
        let now = now_secs();

        let tasks = self.list_tasks(Some(KanbanStatus::Doing), 200)?;
        let mut timed_out = 0usize;

        for task in tasks {
            if task.max_runtime_seconds.is_none() || task.current_run_id.is_none() {
                continue;
            }

            let runs = self.list_task_runs(&task.id, 1)?;
            let run = match runs.first() {
                Some(r) => r,
                None => continue,
            };

            let elapsed = now.saturating_sub(run.started_at);
            let limit = task.max_runtime_seconds.expect("max_runtime_seconds should be set").max(1) as i64;

            if elapsed < limit {
                continue;
            }

            on_overdue(&task.id);
            let error = format!("elapsed {}s > limit {}s", elapsed, limit);

            let _ = self.end_run(
                &task.current_run_id.clone().expect("current_run_id should be set"),
                "timed_out",
                Some("timed_out"),
                None,
                Some(&error),
            );

            self.rt.block_on(async {
                self.db
                    .query("UPDATE kanban_task SET status = 'todo', worker_id = NULL, claim_expires = NULL, current_run_id = NULL, updated_at = $now WHERE id = type::record('kanban_task', $task_id) AND status = 'doing'")
                    .bind(("now", now))
                    .bind(("task_id", task.id.clone()))
                    .await
                    .map_err(|e| AgentError::Database(format!("kanban runtime release: {}", e)))
            })?;

            let payload = serde_json::json!({
                "elapsed_seconds": elapsed,
                "limit_seconds": limit,
            }).to_string();
            self.append_event(&task.id, "timed_out", Some(&payload))?;
            let _ = self.record_task_failure(&task.id, &error, failure_limit);
            timed_out += 1;
        }

        Ok(timed_out)
    }

    pub fn add_comment(
        &self,
        task_id: &str,
        author: &str,
        body: &str,
    ) -> Result<crate::ids::kanban::KanbanComment, AgentError> {
        let author = author.trim();
        let body = body.trim();

        if body.is_empty() {
            return Err(AgentError::Validation("comment body is required".into()));
        }
        if author.is_empty() {
            return Err(AgentError::Validation("comment author is required".into()));
        }
        if self.get_task(task_id)?.is_none() {
            return Err(AgentError::Validation(format!("unknown task {}", task_id)));
        }

        let now = now_secs();
        let comment_id = format!("cmt-{}", &Uuid::new_v4().simple().to_string()[..12]);

        self.rt.block_on(async {
            self.db
                .query("CREATE type::record('kanban_task_comment', $id) SET task_id = $task_id, author = $author, body = $body, created_at = $created_at")
                .bind(("id", comment_id.clone()))
                .bind(("task_id", task_id.to_string()))
                .bind(("author", author.to_string()))
                .bind(("body", body.to_string()))
                .bind(("created_at", now))
                .await
                .map_err(|e| AgentError::Database(format!("kanban comment insert: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;

        Ok(crate::ids::kanban::KanbanComment {
            id: comment_id,
            task_id: task_id.to_string(),
            author: author.to_string(),
            body: body.to_string(),
            created_at: now,
        })
    }

    pub fn list_comments(&self, task_id: &str) -> Result<Vec<crate::ids::kanban::KanbanComment>, AgentError> {
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT * FROM kanban_task_comment WHERE task_id = $task_id ORDER BY created_at ASC")
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban comments: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban comments parse: {}", e)))?;

            let mut out = Vec::new();
            for mut v in result {
                if let Some(obj) = v.as_object_mut()
                    && let Some(id_val) = obj.get("id")
                {
                    let id_str = id_val.as_str().unwrap_or("");
                    obj.insert("id".to_string(), serde_json::json!(clean_record_id(id_str)));
                }
                if let Ok(comment) = serde_json::from_value(v) {
                    out.push(comment);
                }
            }
            Ok(out)
        })
    }

    pub fn block_task(
        &self,
        task_id: &str,
        worker_id: Option<&str>,
        reason: Option<&str>,
    ) -> Result<KanbanTask, AgentError> {
        let now = now_secs();

        let result = self.get_task(task_id)?;
        if result.is_none() {
            return Err(AgentError::Validation(format!("task '{}' not found", task_id)));
        }
        let task = result.expect("task should exist");

        if !matches!(task.status.as_str(), "todo" | "doing") {
            return Err(AgentError::Validation(format!(
                "task '{}' not blocked (wrong status)", task_id
            )));
        }

        if let Some(w) = worker_id
            && task.worker_id.as_deref() != Some(w) && task.worker_id.is_some()
        {
            return Err(AgentError::Validation(format!(
                "task '{}' not blocked (worker mismatch)", task_id
            )));
        }

        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET status = 'blocked', worker_id = NULL, claim_expires = NULL, result = $reason, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("reason", reason.map(|s| s.to_string())))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban block: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;
        let payload = serde_json::json!({ "reason": reason }).to_string();
        self.append_event(task_id, "blocked", Some(&payload))?;

        self.get_task(task_id)?
            .ok_or_else(|| AgentError::Validation(format!("task '{}' missing after block", task_id)))
    }

    pub fn unblock_task(&self, task_id: &str) -> Result<KanbanTask, AgentError> {
        let task = self
            .get_task(task_id)?
            .ok_or_else(|| AgentError::Validation(format!("task '{}' not found", task_id)))?;

        if task.status != "blocked" {
            return Err(AgentError::Validation(format!(
                "task '{}' is not blocked", task_id
            )));
        }

        let now = now_secs();

        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET status = 'todo', worker_id = NULL, claim_expires = NULL, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban unblock: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;
        self.append_event(task_id, "unblocked", None)?;
        let _ = self.recompute_ready(DEFAULT_FAILURE_LIMIT);

        self.get_task(task_id)?
            .ok_or_else(|| AgentError::Validation(format!("task '{}' missing after unblock", task_id)))
    }

    pub fn list_notify_subs(&self) -> Result<Vec<KanbanNotifySub>, AgentError> {
        self.rt.block_on(async {
            let result: Vec<serde_json::Value> = self.db
                .query("SELECT * FROM kanban_notify_sub ORDER BY created_at ASC")
                .await
                .map_err(|e| AgentError::Database(format!("kanban notify subs: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban notify subs parse: {}", e)))?;

            let mut out = Vec::new();
            for mut v in result {
                if let Some(obj) = v.as_object_mut()
                    && let Some(id_val) = obj.get("id")
                {
                    let id_str = id_val.as_str().unwrap_or("");
                    obj.insert("id".to_string(), serde_json::json!(clean_record_id(id_str)));
                }
                if let Ok(sub) = serde_json::from_value(v) {
                    out.push(sub);
                }
            }
            Ok(out)
        })
    }

    pub fn claim_unseen_events_for_sub(
        &self,
        task_id: &str,
        platform: &str,
        chat_id: &str,
        thread_id: Option<&str>,
        terminal_kinds: &[&str],
    ) -> Result<(i64, i64, Vec<KanbanEvent>), AgentError> {
        let thread = thread_id.unwrap_or("");
        let kinds_list = terminal_kinds
            .iter()
            .map(|k| format!("'{}'", k.replace('\'', "''")))
            .collect::<Vec<_>>()
            .join(", ");

        self.rt.block_on(async {
            let sub_result: Vec<serde_json::Value> = self.db
                .query("SELECT last_event_id FROM kanban_notify_sub WHERE task_id = $task_id AND platform = $platform AND chat_id = $chat_id AND thread_id = $thread_id LIMIT 1")
                .bind(("task_id", task_id.to_string()))
                .bind(("platform", platform.to_string()))
                .bind(("chat_id", chat_id.to_string()))
                .bind(("thread_id", thread.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban notify sub lookup: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban notify sub lookup parse: {}", e)))?;

            let old_cursor = sub_result.first()
                .and_then(|v| v.get("last_event_id"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0);

            let query = format!(
                "SELECT * FROM kanban_task_event WHERE task_id = $task_id AND kind IN ({}) AND created_at > $since ORDER BY created_at ASC LIMIT 100",
                kinds_list
            );
            let result: Vec<serde_json::Value> = self.db
                .query(query)
                .bind(("task_id", task_id.to_string()))
                .bind(("since", old_cursor))
                .await
                .map_err(|e| AgentError::Database(format!("kanban unseen events: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban unseen events parse: {}", e)))?;

            let mut events: Vec<KanbanEvent> = Vec::new();
            for mut v in result {
                if let Some(obj) = v.as_object_mut()
                    && let Some(id_val) = obj.get("id")
                {
                    let id_str = id_val.as_str().unwrap_or("");
                    obj.insert("id".to_string(), serde_json::json!(clean_record_id(id_str)));
                }
                if let Ok(ev) = serde_json::from_value(v) {
                    events.push(ev);
                }
            }

            let cursor = events.last().map(|e| e.created_at).unwrap_or(old_cursor);

            if cursor > old_cursor {
                self.db
                    .query("UPDATE kanban_notify_sub SET last_event_id = $cursor WHERE task_id = $task_id AND platform = $platform AND chat_id = $chat_id AND thread_id = $thread_id")
                    .bind(("cursor", cursor))
                    .bind(("task_id", task_id.to_string()))
                    .bind(("platform", platform.to_string()))
                    .bind(("chat_id", chat_id.to_string()))
                    .bind(("thread_id", thread.to_string()))
                    .await
                    .map_err(|e| AgentError::Database(format!("kanban notify cursor advance: {}", e)))?;
            }

            Ok((old_cursor, cursor, events))
        })
    }

    pub fn rewind_notify_cursor(
        &self,
        task_id: &str,
        platform: &str,
        chat_id: &str,
        thread_id: Option<&str>,
        claimed_cursor: i64,
        old_cursor: i64,
    ) -> Result<(), AgentError> {
        let thread = thread_id.unwrap_or("");
        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_notify_sub SET last_event_id = $old WHERE task_id = $task_id AND platform = $platform AND chat_id = $chat_id AND thread_id = $thread_id AND last_event_id = $claimed")
                .bind(("old", old_cursor))
                .bind(("task_id", task_id.to_string()))
                .bind(("platform", platform.to_string()))
                .bind(("chat_id", chat_id.to_string()))
                .bind(("thread_id", thread.to_string()))
                .bind(("claimed", claimed_cursor))
                .await
                .map_err(|e| AgentError::Database(format!("kanban rewind cursor: {}", e)))?;
            Ok::<(), AgentError>(())
        })
    }

    pub fn remove_notify_subs_for_task(&self, task_id: &str) -> Result<(), AgentError> {
        self.rt.block_on(async {
            self.db
                .query("DELETE kanban_notify_sub WHERE task_id = $task_id")
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban remove subs: {}", e)))?;
            Ok::<(), AgentError>(())
        })
    }

    pub fn add_notify_sub(
        &self,
        task_id: &str,
        platform: &str,
        chat_id: &str,
        thread_id: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<(), AgentError> {
        let thread = thread_id.unwrap_or("").to_string();
        let user = user_id.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let now = now_secs();

        self.rt.block_on(async {
            let existing: Vec<serde_json::Value> = self.db
                .query("SELECT * FROM kanban_notify_sub WHERE task_id = $task_id AND platform = $platform AND chat_id = $chat_id AND thread_id = $thread_id LIMIT 1")
                .bind(("task_id", task_id.to_string()))
                .bind(("platform", platform.to_string()))
                .bind(("chat_id", chat_id.to_string()))
                .bind(("thread_id", thread.clone()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban sub lookup: {}", e)))?
                .take(0)
                .map_err(|e| AgentError::Database(format!("kanban sub lookup parse: {}", e)))?;

            if !existing.is_empty() {
                return Ok::<(), AgentError>(());
            }

            self.db
                .query("CREATE kanban_notify_sub SET task_id = $task_id, platform = $platform, chat_id = $chat_id, thread_id = $thread_id, user_id = $user_id, created_at = $created_at, last_event_id = $last_event_id")
                .bind(("task_id", task_id.to_string()))
                .bind(("platform", platform.to_string()))
                .bind(("chat_id", chat_id.to_string()))
                .bind(("thread_id", thread))
                .bind(("user_id", user))
                .bind(("created_at", now))
                .bind(("last_event_id", 0i64))
                .await
                .map_err(|e| AgentError::Database(format!("kanban add sub: {}", e)))?;
            Ok::<(), AgentError>(())
        })
    }

    pub fn set_task_assignee(&self, task_id: &str, assignee: Option<&str>) -> Result<(), AgentError> {
        if self.get_task(task_id)?.is_none() {
            return Err(AgentError::Validation(format!("task '{}' not found", task_id)));
        }
        let assignee = assignee.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let now = now_secs();
        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET assignee = $assignee, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("assignee", assignee.clone()))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban set assignee: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;
        let payload = serde_json::json!({ "assignee": assignee }).to_string();
        self.append_event(task_id, "assigned", Some(&payload))?;
        Ok(())
    }

    pub fn set_task_priority(&self, task_id: &str, priority: i32) -> Result<(), AgentError> {
        if self.get_task(task_id)?.is_none() {
            return Err(AgentError::Validation(format!("task '{}' not found", task_id)));
        }
        let now = now_secs();
        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET priority = $priority, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("priority", priority))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban set priority: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;
        let payload = serde_json::json!({ "priority": priority }).to_string();
        self.append_event(task_id, "priority_changed", Some(&payload))?;
        Ok(())
    }

    pub fn edit_task(&self, task_id: &str, title: Option<&str>, body: Option<&str>) -> Result<(), AgentError> {
        if self.get_task(task_id)?.is_none() {
            return Err(AgentError::Validation(format!("task '{}' not found", task_id)));
        }
        let now = now_secs();
        let mut sets = vec!["updated_at = $now".to_string()];
        if title.is_some() {
            sets.push("title = $title".to_string());
        }
        if body.is_some() {
            sets.push("body = $body".to_string());
        }
        let set_clause = sets.join(", ");
        let query = format!(
            "UPDATE kanban_task SET {} WHERE id = type::record('kanban_task', $task_id)",
            set_clause
        );
        self.rt.block_on(async {
            self.db
                .query(query)
                .bind(("now", now))
                .bind(("title", title.map(str::to_string)))
                .bind(("body", body.map(str::to_string)))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban edit task: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;
        self.append_event(task_id, "edited", None)?;
        Ok(())
    }

    pub fn set_task_status(&self, task_id: &str, status: &str) -> Result<(), AgentError> {
        if self.get_task(task_id)?.is_none() {
            return Err(AgentError::Validation(format!("task '{}' not found", task_id)));
        }

        if status == "todo" {
            let blockers = self.parents_blocking_todo(task_id)?;
            if !blockers.is_empty() {
                let blockers_json: Vec<serde_json::Value> = blockers
                    .iter()
                    .map(|b| serde_json::json!({ "id": b.id, "title": b.title, "status": b.status }))
                    .collect();
                let payload = serde_json::json!({ "blockers": blockers_json }).to_string();
                return Err(AgentError::Validation(format!("{}{}", KANBAN_CONFLICT_PREFIX, payload)));
            }
        }

        let now = now_secs();
        self.rt.block_on(async {
            self.db
                .query("UPDATE kanban_task SET status = $status, updated_at = $now WHERE id = type::record('kanban_task', $task_id)")
                .bind(("status", status.to_string()))
                .bind(("now", now))
                .bind(("task_id", task_id.to_string()))
                .await
                .map_err(|e| AgentError::Database(format!("kanban set status: {}", e)))?;
            Ok::<(), AgentError>(())
        })?;
        let payload = serde_json::json!({ "status": status }).to_string();
        self.append_event(task_id, "status_changed", Some(&payload))?;
        Ok(())
    }

    pub fn clear_all(&self) -> Result<(), AgentError> {
        self.rt.block_on(async {
            self.db
                .query("DELETE kanban_notify_sub")
                .await
                .map_err(|e| AgentError::Database(format!("kanban clear subs: {}", e)))?;
            self.db
                .query("DELETE kanban_task_run")
                .await
                .map_err(|e| AgentError::Database(format!("kanban clear runs: {}", e)))?;
            self.db
                .query("DELETE kanban_task_event")
                .await
                .map_err(|e| AgentError::Database(format!("kanban clear events: {}", e)))?;
            self.db
                .query("DELETE kanban_task_comment")
                .await
                .map_err(|e| AgentError::Database(format!("kanban clear comments: {}", e)))?;
            self.db
                .query("DELETE kanban_task_link")
                .await
                .map_err(|e| AgentError::Database(format!("kanban clear links: {}", e)))?;
            self.db
                .query("DELETE kanban_task")
                .await
                .map_err(|e| AgentError::Database(format!("kanban clear tasks: {}", e)))?;
            Ok::<(), AgentError>(())
        })
    }
}

impl KanbanStore for KanbanDb {
    fn create_task(&self, title: &str, body: Option<&str>, priority: i32) -> Result<KanbanTask, AgentError> {
        KanbanDb::create_task(self, title, body, priority)
    }

    fn create_task_with_runtime(&self, title: &str, body: Option<&str>, priority: i32, max_runtime_seconds: Option<i32>) -> Result<KanbanTask, AgentError> {
        KanbanDb::create_task_with_runtime(self, title, body, priority, max_runtime_seconds)
    }

    fn create_task_with_assignee(&self, title: &str, body: Option<&str>, priority: i32, max_runtime_seconds: Option<i32>, assignee: Option<&str>) -> Result<KanbanTask, AgentError> {
        KanbanDb::create_task_with_assignee(self, title, body, priority, max_runtime_seconds, assignee)
    }

    fn create_triage_task(&self, title: &str, body: Option<&str>, priority: i32) -> Result<KanbanTask, AgentError> {
        KanbanDb::create_triage_task(self, title, body, priority)
    }

    fn create_triage_task_with_assignee(&self, title: &str, body: Option<&str>, priority: i32, assignee: Option<&str>) -> Result<KanbanTask, AgentError> {
        KanbanDb::create_triage_task_with_assignee(self, title, body, priority, assignee)
    }

    fn specify_triage_task(&self, task_id: &str, title: &str, body: Option<&str>, assignee: Option<&str>, author: Option<&str>) -> Result<bool, AgentError> {
        KanbanDb::specify_triage_task(self, task_id, title, body, assignee, author)
    }

    fn apply_default_assignee(&self, task_id: &str, assignee: &str) -> Result<bool, AgentError> {
        KanbanDb::apply_default_assignee(self, task_id, assignee)
    }

    fn decompose_triage_task(&self, task_id: &str, root_assignee: Option<&str>, children: &[KanbanDecomposeChild], author: Option<&str>) -> Result<Option<Vec<String>>, AgentError> {
        KanbanDb::decompose_triage_task(self, task_id, root_assignee, children, author)
    }

    fn get_task(&self, id: &str) -> Result<Option<KanbanTask>, AgentError> {
        KanbanDb::get_task(self, id)
    }

    fn list_tasks(&self, status: Option<KanbanStatus>, limit: usize) -> Result<Vec<KanbanTask>, AgentError> {
        KanbanDb::list_tasks(self, status, limit)
    }

    fn claim_task(&self, task_id: &str, worker_id: &str, ttl_secs: i64) -> Result<KanbanTask, AgentError> {
        KanbanDb::claim_task(self, task_id, worker_id, ttl_secs)
    }

    fn release_task(&self, task_id: &str, worker_id: Option<&str>) -> Result<KanbanTask, AgentError> {
        KanbanDb::release_task(self, task_id, worker_id)
    }

    fn complete_task(&self, task_id: &str, worker_id: Option<&str>, result: Option<&str>) -> Result<KanbanTask, AgentError> {
        KanbanDb::complete_task(self, task_id, worker_id, result)
    }

    fn heartbeat_task(&self, task_id: &str, worker_id: &str, ttl_secs: i64) -> Result<(), AgentError> {
        KanbanDb::heartbeat_task(self, task_id, worker_id, ttl_secs)
    }

    fn record_task_failure(&self, task_id: &str, error: &str, failure_limit: u32) -> Result<bool, AgentError> {
        KanbanDb::record_task_failure(self, task_id, error, failure_limit)
    }

    fn recompute_ready(&self, failure_limit: u32) -> Result<usize, AgentError> {
        KanbanDb::recompute_ready(self, failure_limit)
    }

    fn list_task_runs(&self, task_id: &str, limit: usize) -> Result<Vec<KanbanRun>, AgentError> {
        KanbanDb::list_task_runs(self, task_id, limit)
    }

    fn handle_worker_failure(&self, task_id: &str, worker_id: &str, error: &str, failure_limit: u32) -> Result<bool, AgentError> {
        KanbanDb::handle_worker_failure(self, task_id, worker_id, error, failure_limit)
    }

    fn requeue_rate_limited(&self, task_id: &str, worker_id: &str, error: &str) -> Result<(), AgentError> {
        KanbanDb::requeue_rate_limited(self, task_id, worker_id, error)
    }

    fn latest_ended_run(&self, task_id: &str) -> Result<Option<KanbanRun>, AgentError> {
        KanbanDb::latest_ended_run(self, task_id)
    }

    fn set_scheduled_at(&self, task_id: &str, at: Option<i64>) -> Result<(), AgentError> {
        KanbanDb::set_scheduled_at(self, task_id, at)
    }

    fn list_claimable_tasks(&self, limit: usize) -> Result<Vec<KanbanTask>, AgentError> {
        KanbanDb::list_claimable_tasks(self, limit)
    }

    fn count_doing_tasks(&self) -> Result<usize, AgentError> {
        KanbanDb::count_doing_tasks(self)
    }

    fn link_tasks(&self, parent_id: &str, child_id: &str) -> Result<(), AgentError> {
        KanbanDb::link_tasks(self, parent_id, child_id)
    }

    fn parent_ids(&self, task_id: &str) -> Result<Vec<String>, AgentError> {
        KanbanDb::parent_ids(self, task_id)
    }

    fn child_ids(&self, task_id: &str) -> Result<Vec<String>, AgentError> {
        KanbanDb::child_ids(self, task_id)
    }

    fn list_events_after(&self, since_id: i64, limit: usize) -> Result<(i64, Vec<KanbanEvent>), AgentError> {
        KanbanDb::list_events_after(self, since_id, limit)
    }

    fn default_claim_ttl_secs(&self) -> i64 {
        KanbanDb::default_claim_ttl_secs(self)
    }

    fn list_notify_subs(&self) -> Result<Vec<KanbanNotifySub>, AgentError> {
        KanbanDb::list_notify_subs(self)
    }

    fn claim_unseen_events_for_sub(
        &self,
        task_id: &str,
        platform: &str,
        chat_id: &str,
        thread_id: Option<&str>,
        terminal_kinds: &[&str],
    ) -> Result<(i64, i64, Vec<KanbanEvent>), AgentError> {
        KanbanDb::claim_unseen_events_for_sub(self, task_id, platform, chat_id, thread_id, terminal_kinds)
    }

    fn rewind_notify_cursor(
        &self,
        task_id: &str,
        platform: &str,
        chat_id: &str,
        thread_id: Option<&str>,
        claimed_cursor: i64,
        old_cursor: i64,
    ) -> Result<(), AgentError> {
        KanbanDb::rewind_notify_cursor(self, task_id, platform, chat_id, thread_id, claimed_cursor, old_cursor)
    }

    fn remove_notify_subs_for_task(&self, task_id: &str) -> Result<(), AgentError> {
        KanbanDb::remove_notify_subs_for_task(self, task_id)
    }

    fn add_notify_sub(
        &self,
        task_id: &str,
        platform: &str,
        chat_id: &str,
        thread_id: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<(), AgentError> {
        KanbanDb::add_notify_sub(self, task_id, platform, chat_id, thread_id, user_id)
    }

    fn set_task_assignee(&self, task_id: &str, assignee: Option<&str>) -> Result<(), AgentError> {
        KanbanDb::set_task_assignee(self, task_id, assignee)
    }

    fn set_task_priority(&self, task_id: &str, priority: i32) -> Result<(), AgentError> {
        KanbanDb::set_task_priority(self, task_id, priority)
    }

    fn edit_task(&self, task_id: &str, title: Option<&str>, body: Option<&str>) -> Result<(), AgentError> {
        KanbanDb::edit_task(self, task_id, title, body)
    }

    fn set_task_status(&self, task_id: &str, status: &str) -> Result<(), AgentError> {
        KanbanDb::set_task_status(self, task_id, status)
    }
}