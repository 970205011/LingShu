//! # Store IDS
//!
//! Cron job storage and management.
//!
//! This module defines the **business contract** for cron job persistence.
//! Implementation details live in `app/`.

pub use crate::app::store::{
    CronJob, CronJobBuilder, CronStore, Deliver, JobState, Origin, RepeatConfig, TickLock,
    advance_pre_exec, create_job, cron_dir, format_ts, jobs_file, load_store, mark_job_run,
    output_dir, resolve_job_index, save_output, save_store,
};
