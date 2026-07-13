//! # edgecrab-state
//!
//! Persistence layer: SQLite/SurrealDB session database, config manager,
//! memory store, skill store, cron scheduler.
//!
//! # Database Backend Selection
//!
//! This crate supports two database backends, selected via feature flags:
//!
//! - `surrealdb` (default): SurrealDB with vector search, real-time subscriptions
//! - `sqlite`: SQLite with WAL mode and FTS5 full-text search (legacy)
//!
//! The public API is identical regardless of which backend is selected.
//!
//! # Note on Kanban Module
//!
//! The kanban module currently only supports SQLite. When using `surrealdb`
//! feature, kanban functionality is disabled.

#![deny(clippy::unwrap_used)]
#![cfg_attr(test, allow(clippy::unwrap_used))]

// ── Database backend selection ──────────────────────────────────────────────

#[cfg(feature = "sqlite")]
pub mod session_db;

#[cfg(feature = "surrealdb")]
pub mod session_db_surreal;

#[cfg(feature = "surrealdb")]
pub mod surreal_backend;

// ── Kanban module ─────────────────────────────────────────────────────────────

#[cfg(feature = "surrealdb")]
pub mod kanban_db_surreal;

#[cfg(feature = "sqlite")]
pub mod kanban_db;

pub mod kanban_board;
pub mod kanban_worker_context;

#[cfg(feature = "sqlite")]
pub mod kanban_rate_limit;

// ── Re-exports ──────────────────────────────────────────────────────────────

pub use kanban_board::{
    DEFAULT_BOARD, ensure_board, get_current_board, kanban_db_path_for_board, kanban_home,
    list_board_slugs, set_current_board,
};

#[cfg(feature = "surrealdb")]
pub use kanban_db_surreal::{
    KanbanComment, KanbanDb, KanbanDecomposeChild, KanbanEvent, KanbanNotifySub, KanbanRun,
    KanbanStatus, KanbanTask, DEFAULT_FAILURE_LIMIT, KANBAN_NOTIFY_TERMINAL_KINDS,
};

#[cfg(feature = "sqlite")]
pub use kanban_db::{
    KanbanComment, KanbanDb, KanbanDecomposeChild, KanbanEvent, KanbanNotifySub, KanbanRun,
    KanbanStatus, KanbanTask, DEFAULT_FAILURE_LIMIT, KANBAN_NOTIFY_TERMINAL_KINDS,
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

#[cfg(feature = "surrealdb")]
pub use surreal_backend::{
    ensure_surreal_available, ensure_surreal_running, surreal_status, surreal_stop,
};