//! # Internal Implementation
//!
//! This module contains the internal implementation of lingshu-state.
//! External consumers should NOT use this module directly.
//! Use `ids::*` instead.
//!
//! ## Organization
//!
//! Implementation files are organized by **business domain**, with technology suffix:
//! - `kanban_core.rs` - Kanban board core logic
//! - `kanban_surreal.rs` - Kanban SurrealDB implementation
//! - `kanban_worker.rs` - Kanban worker context
//! - `session_surreal.rs` - Session SurrealDB implementation
//! - `surreal_backend.rs` - SurrealDB lifecycle management

pub mod kanban_core;
pub mod kanban_surreal;
pub mod kanban_worker;
pub mod session_surreal;
pub mod surreal_backend;