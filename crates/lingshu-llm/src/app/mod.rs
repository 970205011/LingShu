//! # Internal Implementation
//!
//! This module contains the internal implementation of lingshu-llm.
//! External consumers should NOT use this module directly.
//! Use `ids::*` instead.

pub mod client;
pub mod config;
pub mod discovery;
pub mod error;
pub mod fallback;
pub mod imagegen;
pub mod model_catalog;
pub mod model_cost_guard;
pub mod pricing;
pub mod traits;
pub mod types;