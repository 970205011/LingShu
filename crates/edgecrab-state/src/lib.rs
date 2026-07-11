//! # edgecrab-state
//!
//! Persistence layer: SQLite/SurrealDB session database, config manager,
//! memory store, skill store, cron scheduler.
//!
//! # Database Backend Selection
//!
//! This crate supports two database backends, selected via feature flags:
//!
//! - `sqlite` (default): SQLite with WAL mode and FTS5 full-text search
//! - `surrealdb`: SurrealDB with vector search capabilities
//!
//! The public API is identical regardless of which backend is selected.

#![deny(clippy::unwrap_used)]
#![cfg_attr(test, allow(clippy::unwrap_used))]

// ── Database backend selection ──────────────────────────────────────────────

#[cfg(feature = "sqlite")]
pub mod session_db;

#[cfg(feature = "surrealdb")]
pub mod session_db_surreal;

// ── Common modules ──────────────────────────────────────────────────────────

pub mod kanban_db;
pub mod kanban_board;
pub mod kanban_rate_limit;
pub mod kanban_worker_context;

// ── Re-exports ──────────────────────────────────────────────────────────────

pub use kanban_board::{
    DEFAULT_BOARD, ensure_board, get_current_board, kanban_db_path_for_board, kanban_home,
    list_board_slugs, set_current_board,
};
pub use kanban_db::{
    KanbanComment, KanbanDb, KanbanDecomposeChild, KanbanEvent, KanbanNotifySub, KanbanRun,
    KanbanStatus, KanbanTask, DEFAULT_FAILURE_LIMIT, KANBAN_NOTIFY_TERMINAL_KINDS, kanban_db_path,
};
pub use kanban_worker_context::build_worker_context;

// Re-export types based on feature flag
#[cfg(feature = "sqlite")]
pub use session_db::{
    DailyActivity, HandoffRecord, InsightsOverview, InsightsReport, ModelBreakdown,
    ModelTransferRecord, PendingSessionHandoff, PlatformBreakdown, SearchResult, SessionDb,
    SessionExport, SessionHandoffStatus, SessionRecord, SessionRichSummary, SessionSearchHit,
    SessionStats, SessionSummary, StoredGoalState, StoredSubGoal, ToolUsage,
};

#[cfg(feature = "surrealdb")]
pub use session_db_surreal::{
    DailyActivity, HandoffRecord, InsightsOverview, InsightsReport, ModelBreakdown,
    ModelTransferRecord, PendingSessionHandoff, PlatformBreakdown, SearchResult, SessionDb,
    SessionExport, SessionHandoffStatus, SessionRecord, SessionRichSummary, SessionSearchHit,
    SessionStats, SessionSummary, StoredGoalState, StoredSubGoal, ToolUsage,
};