//! # Kanban IDS
//!
//! Kanban board management and task tracking.
//!
//! This module defines the **business contract** for the Kanban subsystem.
//! Implementation details (like SurrealDB code) live in `app/`.

pub use crate::app::kanban_core::{
    DEFAULT_BOARD, ensure_board, get_current_board, kanban_db_path_for_board, kanban_home,
    list_board_slugs, set_current_board,
};
pub use crate::app::kanban_surreal::{
    KanbanComment, KanbanDb, KanbanDecomposeChild, KanbanEvent, KanbanNotifySub, KanbanRun,
    KanbanStatus, KanbanTask, DEFAULT_FAILURE_LIMIT, KANBAN_NOTIFY_TERMINAL_KINDS,
};
pub use crate::app::kanban_worker::build_worker_context;
