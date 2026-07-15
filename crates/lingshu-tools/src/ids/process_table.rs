//! # Process Table IDS
//!
//! Process management interface.
//!
//! This module defines the **business contract** for process tracking.
//! Implementation details live in `app/`.

pub use crate::process_table::{ProcessTable, WatchEvent, WatchEventType, format_watch_activity_notice};