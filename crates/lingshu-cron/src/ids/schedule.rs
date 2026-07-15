//! # Schedule IDS
//!
//! Schedule parsing and computation.
//!
//! This module defines the **business contract** for cron schedule handling.
//! Implementation details live in `app/`.

pub use crate::app::schedule::{
    Schedule, advance_next_run_past_now, compute_next_run, parse_duration_minutes, parse_schedule,
    schedule_display,
};
