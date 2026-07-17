//! # Kanban IDS
//!
//! Kanban board management and task tracking.
//!
//! This module defines the **business contract** for the Kanban subsystem.
//! Implementation details (like SurrealDB code) live in `app/`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use lingshu_types::AgentError;

pub const DEFAULT_BOARD: &str = "default";
pub const DEFAULT_FAILURE_LIMIT: u32 = 2;

pub const KANBAN_NOTIFY_TERMINAL_KINDS: &[&str] = &[
    "completed",
    "blocked",
    "gave_up",
    "spawn_auto_blocked",
    "crashed",
    "timed_out",
];

/// Prefix for structured 409 conflict responses embedded in `AgentError::Validation`.
pub const KANBAN_CONFLICT_PREFIX: &str = "KANBAN_CONFLICT:";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KanbanStatus {
    Triage,
    Todo,
    Doing,
    Done,
    Blocked,
    Archived,
}

impl KanbanStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Triage => "triage",
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Done => "done",
            Self::Blocked => "blocked",
            Self::Archived => "archived",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "triage" => Some(Self::Triage),
            "todo" | "ready" => Some(Self::Todo),
            "doing" | "running" => Some(Self::Doing),
            "done" | "complete" | "completed" => Some(Self::Done),
            "blocked" | "block" => Some(Self::Blocked),
            "archived" | "archive" => Some(Self::Archived),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanDecomposeChild {
    pub title: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub assignee: Option<String>,
    #[serde(default)]
    pub parents: Vec<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanComment {
    pub id: String,
    pub task_id: String,
    pub author: String,
    pub body: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanRun {
    pub id: String,
    pub task_id: String,
    pub status: String,
    pub worker_id: Option<String>,
    pub claim_expires: Option<i64>,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub outcome: Option<String>,
    pub summary: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanEvent {
    pub id: String,
    pub task_id: String,
    pub kind: String,
    pub payload: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanNotifySub {
    pub task_id: String,
    pub platform: String,
    pub chat_id: String,
    pub thread_id: String,
    pub user_id: Option<String>,
    pub created_at: i64,
    pub last_event_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanTask {
    pub id: String,
    pub title: String,
    pub body: Option<String>,
    pub status: String,
    pub priority: i32,
    pub worker_id: Option<String>,
    pub claim_expires: Option<i64>,
    pub result: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(default)]
    pub consecutive_failures: i32,
    #[serde(default)]
    pub last_failure_error: Option<String>,
    #[serde(default)]
    pub max_retries: Option<i32>,
    #[serde(default)]
    pub current_run_id: Option<String>,
    #[serde(default)]
    pub max_runtime_seconds: Option<i32>,
    #[serde(default)]
    pub assignee: Option<String>,
    #[serde(default)]
    pub scheduled_at: Option<i64>,
}

pub trait KanbanStore: Send + Sync {
    fn create_task(&self, title: &str, body: Option<&str>, priority: i32) -> Result<KanbanTask, AgentError>;
    fn create_task_with_runtime(&self, title: &str, body: Option<&str>, priority: i32, max_runtime_seconds: Option<i32>) -> Result<KanbanTask, AgentError>;
    fn create_task_with_assignee(&self, title: &str, body: Option<&str>, priority: i32, max_runtime_seconds: Option<i32>, assignee: Option<&str>) -> Result<KanbanTask, AgentError>;
    fn create_triage_task(&self, title: &str, body: Option<&str>, priority: i32) -> Result<KanbanTask, AgentError>;
    fn create_triage_task_with_assignee(&self, title: &str, body: Option<&str>, priority: i32, assignee: Option<&str>) -> Result<KanbanTask, AgentError>;
    fn specify_triage_task(&self, task_id: &str, title: &str, body: Option<&str>, assignee: Option<&str>, author: Option<&str>) -> Result<bool, AgentError>;
    fn apply_default_assignee(&self, task_id: &str, assignee: &str) -> Result<bool, AgentError>;
    fn decompose_triage_task(&self, task_id: &str, root_assignee: Option<&str>, children: &[KanbanDecomposeChild], author: Option<&str>) -> Result<Option<Vec<String>>, AgentError>;
    fn get_task(&self, id: &str) -> Result<Option<KanbanTask>, AgentError>;
    fn list_tasks(&self, status: Option<KanbanStatus>, limit: usize) -> Result<Vec<KanbanTask>, AgentError>;
    fn claim_task(&self, task_id: &str, worker_id: &str, ttl_secs: i64) -> Result<KanbanTask, AgentError>;
    fn release_task(&self, task_id: &str, worker_id: Option<&str>) -> Result<KanbanTask, AgentError>;
    fn complete_task(&self, task_id: &str, worker_id: Option<&str>, result: Option<&str>) -> Result<KanbanTask, AgentError>;
    fn heartbeat_task(&self, task_id: &str, worker_id: &str, ttl_secs: i64) -> Result<(), AgentError>;
    fn record_task_failure(&self, task_id: &str, error: &str, failure_limit: u32) -> Result<bool, AgentError>;
    fn recompute_ready(&self, failure_limit: u32) -> Result<usize, AgentError>;
    fn list_task_runs(&self, task_id: &str, limit: usize) -> Result<Vec<KanbanRun>, AgentError>;
    fn handle_worker_failure(&self, task_id: &str, worker_id: &str, error: &str, failure_limit: u32) -> Result<bool, AgentError>;
    fn requeue_rate_limited(&self, task_id: &str, worker_id: &str, error: &str) -> Result<(), AgentError>;
    fn latest_ended_run(&self, task_id: &str) -> Result<Option<KanbanRun>, AgentError>;
    fn set_scheduled_at(&self, task_id: &str, at: Option<i64>) -> Result<(), AgentError>;
    fn list_claimable_tasks(&self, limit: usize) -> Result<Vec<KanbanTask>, AgentError>;
    fn count_doing_tasks(&self) -> Result<usize, AgentError>;
    fn link_tasks(&self, parent_id: &str, child_id: &str) -> Result<(), AgentError>;
    fn parent_ids(&self, task_id: &str) -> Result<Vec<String>, AgentError>;
    fn child_ids(&self, task_id: &str) -> Result<Vec<String>, AgentError>;
    fn list_events_after(&self, since_id: i64, limit: usize) -> Result<(i64, Vec<KanbanEvent>), AgentError>;
    fn default_claim_ttl_secs(&self) -> i64;
    fn list_notify_subs(&self) -> Result<Vec<KanbanNotifySub>, AgentError>;
    fn claim_unseen_events_for_sub(
        &self,
        task_id: &str,
        platform: &str,
        chat_id: &str,
        thread_id: Option<&str>,
        terminal_kinds: &[&str],
    ) -> Result<(i64, i64, Vec<KanbanEvent>), AgentError>;
    fn rewind_notify_cursor(
        &self,
        task_id: &str,
        platform: &str,
        chat_id: &str,
        thread_id: Option<&str>,
        claimed_cursor: i64,
        old_cursor: i64,
    ) -> Result<(), AgentError>;
    fn remove_notify_subs_for_task(&self, task_id: &str) -> Result<(), AgentError>;
    fn add_notify_sub(
        &self,
        task_id: &str,
        platform: &str,
        chat_id: &str,
        thread_id: Option<&str>,
        user_id: Option<&str>,
    ) -> Result<(), AgentError>;
    fn set_task_assignee(&self, task_id: &str, assignee: Option<&str>) -> Result<(), AgentError>;
    fn set_task_priority(&self, task_id: &str, priority: i32) -> Result<(), AgentError>;
    fn edit_task(&self, task_id: &str, title: Option<&str>, body: Option<&str>) -> Result<(), AgentError>;
    fn set_task_status(&self, task_id: &str, status: &str) -> Result<(), AgentError>;
}

pub fn kanban_home(home: Option<&Path>) -> PathBuf {
    home.map(Path::to_path_buf)
        .or_else(|| std::env::var("LINGSHU_HOME").ok().map(PathBuf::from))
        .or_else(|| dirs::home_dir().map(|h| h.join(".lingshu")))
        .unwrap_or_else(|| PathBuf::from(".lingshu"))
}

pub fn get_current_board(home: &Path) -> String {
    if let Some(slug) = env_board_override() {
        return slug;
    }
    let current = home.join("kanban/current");
    std::fs::read_to_string(&current)
        .ok()
        .and_then(|s| normalize_board_slug(Some(s.trim())))
        .unwrap_or_else(|| DEFAULT_BOARD.to_string())
}

pub fn set_current_board(home: &Path, slug: &str) -> Result<(), AgentError> {
    let slug = normalize_board_slug(Some(slug)).ok_or_else(|| {
        AgentError::Validation(format!(
            "invalid board slug '{slug}' (lowercase alphanumerics, hyphens, underscores; 1-64 chars)"
        ))
    })?;
    let dir = home.join("kanban");
    std::fs::create_dir_all(&dir).map_err(AgentError::Io)?;
    std::fs::write(dir.join("current"), format!("{slug}\n")).map_err(AgentError::Io)?;
    Ok(())
}

pub fn kanban_db_path_for_board(home: &Path, board: Option<&str>) -> PathBuf {
    if let Some(path) = env_db_override() {
        return path;
    }
    let slug = board
        .and_then(|b| normalize_board_slug(Some(b)))
        .unwrap_or_else(|| get_current_board(home));
    if slug == DEFAULT_BOARD {
        home.join("kanban.db")
    } else {
        board_dir(home, &slug).join("kanban.db")
    }
}

pub fn list_board_slugs(home: &Path) -> Vec<String> {
    let mut boards = vec![DEFAULT_BOARD.to_string()];
    let boards_root = home.join("kanban/boards");
    if let Ok(entries) = std::fs::read_dir(&boards_root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.join("kanban.db").exists()
                && let Some(name) = entry.file_name().to_str()
                && normalize_board_slug(Some(name)).is_some()
            {
                boards.push(name.to_ascii_lowercase());
            }
        }
    }
    boards.sort();
    boards.dedup();
    boards
}

pub fn ensure_board(home: &Path, slug: &str) -> Result<PathBuf, AgentError> {
    let slug = normalize_board_slug(Some(slug)).ok_or_else(|| {
        AgentError::Validation(format!("invalid board slug '{slug}'"))
    })?;
    if slug == DEFAULT_BOARD {
        return Ok(kanban_db_path_for_board(home, Some(DEFAULT_BOARD)));
    }
    let dir = board_dir(home, &slug);
    std::fs::create_dir_all(&dir).map_err(AgentError::Io)?;
    Ok(dir.join("kanban.db"))
}

fn board_dir(home: &Path, slug: &str) -> PathBuf {
    home.join("kanban/boards").join(slug)
}

fn env_db_override() -> Option<PathBuf> {
    std::env::var("LINGSHU_KANBAN_DB")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
}

fn env_board_override() -> Option<String> {
    std::env::var("LINGSHU_KANBAN_BOARD")
        .ok()
        .and_then(|s| normalize_board_slug(Some(&s)))
}

fn normalize_board_slug(slug: Option<&str>) -> Option<String> {
    let s = slug?.trim().to_ascii_lowercase();
    if s.is_empty() || s.len() > 64 {
        return None;
    }
    let mut chars = s.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphanumeric() {
        return None;
    }
    for c in chars {
        if !(c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return None;
        }
    }
    Some(s)
}
