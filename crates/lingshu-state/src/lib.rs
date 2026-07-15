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
//!
//! ## Architecture
//!
//! ```text
//!   lingshu-state
//!   ├── src/
//!   │   ├── ids/           — Public interface definitions (IDS)
//!   │   │   ├── kanban.rs  — Kanban board management
//!   │   │   ├── session.rs — Session database
//!   │   │   └── surreal.rs — SurrealDB backend
//!   │   ├── app/           — Internal implementation
//!   │   │   ├── session_db_surreal.rs
//!   │   │   ├── surreal_backend.rs
//!   │   │   ├── kanban_db_surreal.rs
//!   │   │   ├── kanban_board.rs
//!   │   │   └── kanban_worker_context.rs
//!   │   └── lib.rs         — Minimal entry point
//!   ├── tests/             — Acceptance tests
//!   └── README.md          — Module charter
//! ```

#![deny(clippy::unwrap_used)]
#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod ids;
pub use ids::*;

pub(crate) mod app;