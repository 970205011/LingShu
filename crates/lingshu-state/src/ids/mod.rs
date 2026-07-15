//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-state crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Organization
//!
//! IDS modules are organized by **business domain**, not by implementation technology.
//! - `kanban.rs` - Kanban board subsystem contract
//! - `session.rs` - Session management subsystem contract
//!
//! Implementation details (like SurrealDB-specific code) live in `app/`.

pub use self::kanban::{
    KanbanComment, KanbanDb, KanbanDecomposeChild, KanbanEvent, KanbanNotifySub, KanbanRun,
    KanbanStatus, KanbanTask, build_worker_context, ensure_board, get_current_board,
    kanban_db_path_for_board, kanban_home, list_board_slugs, set_current_board,
};
pub use self::session::{
    DailyActivity, HandoffRecord, InsightsOverview, InsightsReport, ModelBreakdown,
    ModelTransferRecord, PendingSessionHandoff, PlatformBreakdown, SearchResult, SessionDb,
    SessionExport, SessionHandoffStatus, SessionRecord, SessionRichSummary, SessionSearchHit,
    SessionStats, SessionSummary, StoredGoalState, StoredSubGoal, ToolUsage,
};

pub mod kanban;
pub mod session;