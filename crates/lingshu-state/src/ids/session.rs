//! # Session Database IDS
//!
//! Session persistence and management.
//!
//! This module defines the **business contract** for the Session subsystem.
//! Implementation details (like SurrealDB code) live in `app/`.

pub use crate::app::session_surreal::{
    DailyActivity, HandoffRecord, InsightsOverview, InsightsReport, ModelBreakdown,
    ModelTransferRecord, PendingSessionHandoff, PlatformBreakdown, SearchResult, SessionDb,
    SessionExport, SessionHandoffStatus, SessionRecord, SessionRichSummary, SessionSearchHit,
    SessionStats, SessionSummary, StoredGoalState, StoredSubGoal, ToolUsage,
};
