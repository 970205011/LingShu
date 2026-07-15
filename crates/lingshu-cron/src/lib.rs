//! # lingshu-cron
//!
//! Shared cron scheduling library for Lingshu.
//!
//! ## Public API
//!
//! **Recommended**: Use the `ids` module for all external interactions:
//! ```rust
//! use lingshu_cron::ids::*;
//! ```
//!
//! ## Architecture
//!
//! ```text
//!   lingshu-cron
//!   ├── src/
//!   │   ├── ids/              — Public interface definitions (IDS)
//!   │   │   ├── mod.rs
//!   │   │   ├── schedule.rs   — Schedule parsing contract
//!   │   │   ├── store.rs      — Job storage contract
//!   │   │   └── scan.rs       — Prompt scanning contract
//!   │   ├── app/              — Internal implementation
//!   │   │   ├── scan.rs
//!   │   │   ├── schedule.rs
//!   │   │   ├── store.rs
//!   │   │   └── time.rs
//!   │   └── lib.rs            — Minimal entry point
//!   ├── tests/                — Acceptance tests
//!   └── README.md             — Module charter
//! ```

#![deny(clippy::unwrap_used)]

pub mod ids;
pub use ids::*;

pub(crate) mod app;

pub const SILENT_MARKER: &str = "[SILENT]";

pub const SILENT_HINT: &str = "\
[SYSTEM: If you have nothing new or noteworthy to report, respond with exactly \
\"[SILENT]\" (optionally followed by a brief internal note). This suppresses \
delivery to the user while still saving output locally. Only use [SILENT] when \
there are genuinely no changes worth reporting.]\n\n";