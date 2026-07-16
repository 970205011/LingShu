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
//!   │   │   ├── kanban.rs  — KanbanStore trait + data structures
//!   │   │   └── session.rs — SessionStore trait + data structures
//!   │   ├── app/           — Internal implementation
//!   │   │   ├── kanban_surreal.rs — KanbanStore impl for SurrealDB
//!   │   │   ├── session_surreal.rs — SessionStore impl for SurrealDB
//!   │   │   ├── kanban_core.rs     — Kanban core logic
//!   │   │   ├── kanban_worker.rs   — Kanban worker context
//!   │   │   └── surreal_backend.rs — SurrealDB lifecycle management
//!   │   └── lib.rs         — Minimal entry point (pub use only)
//!   ├── tests/             — Acceptance tests
//!   └── README.md          — Module charter
//! ```
//!
//! ## Design Principles
//!
//! - **IDS layer**: Pure business contracts (trait + data structures), no tech-specific names
//! - **app layer**: Implementation details, isolated from external consumers
//! - **Trait-based**: External modules depend on traits, not concrete implementations

#![deny(clippy::unwrap_used)]
#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod ids;
pub use ids::*;

pub(crate) mod app;

pub use app::surreal_backend::{
    ensure_surreal_available, ensure_surreal_running, surreal_status, surreal_stop,
};