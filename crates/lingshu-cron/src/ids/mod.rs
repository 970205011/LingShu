//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-cron crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Organization
//!
//! IDS modules are organized by **business domain**, not by implementation technology.
//! - `schedule.rs` - Schedule parsing and computation
//! - `store.rs` - Cron job storage and management
//! - `scan.rs` - Prompt security scanning

pub use self::schedule::{
    Schedule, advance_next_run_past_now, compute_next_run, parse_duration_minutes, parse_schedule,
    schedule_display,
};
pub use self::store::{
    CronJob, CronJobBuilder, CronStore, Deliver, JobState, Origin, RepeatConfig, TickLock,
    advance_pre_exec, create_job, cron_dir, format_ts, jobs_file, load_store, mark_job_run,
    output_dir, resolve_job_index, save_output, save_store,
};
pub use self::scan::scan_cron_prompt;
pub use crate::{SILENT_MARKER, SILENT_HINT};

pub mod schedule;
pub mod store;
pub mod scan;