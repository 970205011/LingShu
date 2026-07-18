//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-plugins crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Organization
//!
//! IDS modules are organized by **business domain**, not by implementation technology.
//! - `config.rs` - Plugin configuration interface
//! - `discovery.rs` - Plugin discovery interface
//! - `error.rs` - Plugin error types
//! - `guard.rs` - Plugin security guard interface
//! - `hermes.rs` - Hermes plugin interface
//! - `hub.rs` - Plugin hub interface
//! - `manifest.rs` - Plugin manifest interface
//! - `types.rs` - Shared types

pub use self::config::*;
pub use self::context::*;
pub use self::discovery::*;
pub use self::error::*;
pub use self::guard::*;
pub use self::hermes::*;
pub use self::hub::*;
pub use self::manifest::*;
pub use self::script::*;
pub use self::tool_server::*;
pub use self::types::*;

pub mod config;
pub mod context;
pub mod discovery;
pub mod error;
pub mod guard;
pub mod hermes;
pub mod hub;
pub mod manifest;
pub mod script;
pub mod tool_server;
pub mod types;