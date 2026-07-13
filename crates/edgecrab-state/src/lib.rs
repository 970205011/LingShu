//! # edgecrab-state
//!
//! Persistence layer: SurrealDB session database, config manager,
//! memory store, skill store, cron scheduler.
//!
//! # Database Backend
//!
//! This crate uses SurrealDB with vector search and real-time subscriptions.

#![deny(clippy::unwrap_used)]
#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod session_db_surreal;
pub mod surreal_backend;
pub mod kanban_db_surreal;
pub mod kanban_board;
pub mod kanban_worker_context;

pub use kanban_board::{
    DEFAULT_BOARD, ensure_board, get_current_board, kanban_db_path_for_board, kanban_home,
    list_board_slugs, set_current_board,
};

pub use kanban_db_surreal::{
    KanbanComment, KanbanDb, KanbanDecomposeChild, KanbanEvent, KanbanNotifySub, KanbanRun,
    KanbanStatus, KanbanTask, DEFAULT_FAILURE_LIMIT, KANBAN_NOTIFY_TERMINAL_KINDS,
};

pub use kanban_worker_context::build_worker_context;

pub use session_db_surreal::{
    DailyActivity, HandoffRecord, InsightsOverview, InsightsReport, ModelBreakdown,
    ModelTransferRecord, PendingSessionHandoff, PlatformBreakdown, SearchResult, SessionDb,
    SessionExport, SessionHandoffStatus, SessionRecord, SessionRichSummary, SessionSearchHit,
    SessionStats, SessionSummary, StoredGoalState, StoredSubGoal, ToolUsage,
};

pub use surreal_backend::{
    ensure_surreal_available, ensure_surreal_running, surreal_status, surreal_stop,
};
