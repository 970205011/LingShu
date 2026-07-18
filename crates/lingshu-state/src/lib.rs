//! # lingshu-state
//!
//! Persistence layer: SurrealDB session database, config manager,
//! memory store, skill store, cron scheduler.
//!
//! ## Public API
//!
//! **Recommended**: Use the `ids` module for all external interactions:
//! ```rust
//! use lingshu_state::ids::*;
//! ```

#![deny(clippy::unwrap_used)]
#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod ids;
pub use ids::*;

pub(crate) mod app;