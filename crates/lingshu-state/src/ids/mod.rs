//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-state crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Organization
//!
//! IDS modules are organized by **business domain**, not by implementation technology.
//! - `kanban.rs` - Kanban board subsystem contract (KanbanStore trait + data structures)
//! - `session.rs` - Session management subsystem contract (SessionStore trait + data structures)
//!
//! Implementation details (like SurrealDB-specific code) live in `app/`.

pub use self::kanban::{
    DEFAULT_BOARD, DEFAULT_FAILURE_LIMIT, ensure_board, get_current_board,
    kanban_db_path_for_board, kanban_home, KanbanComment, KanbanDecomposeChild, KanbanEvent,
    KanbanNotifySub, KanbanRun, KanbanStatus, KanbanStore, KanbanTask, KANBAN_NOTIFY_TERMINAL_KINDS,
    list_board_slugs, set_current_board,
};
pub use self::session::{
    DailyActivity, HandoffRecord, InsightsOverview, InsightsReport, ModelBreakdown,
    ModelTransferRecord, PendingSessionHandoff, PlatformBreakdown, SearchResult,
    SessionExport, SessionHandoffStatus, SessionRecord, SessionRichSummary, SessionSearchHit,
    SessionStats, SessionStore, SessionSummary, StoredGoalState, StoredSubGoal, ToolUsage,
};
pub use self::surreal_backend::{
    ensure_surreal_available, ensure_surreal_running, surreal_status, surreal_stop,
};

pub use crate::app::kanban_worker::build_worker_context;
pub use crate::app::session_surreal::SessionDb;
pub use crate::app::kanban_surreal::KanbanDb;

pub mod kanban;
pub mod session;
pub mod surreal_backend;