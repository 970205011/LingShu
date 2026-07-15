//! # Scan IDS
//!
//! Prompt security scanning for cron jobs.
//!
//! This module defines the **business contract** for prompt security scanning.
//! Implementation details live in `app/`.

pub use crate::app::scan::scan_cron_prompt;
