//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-embedding crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Organization
//!
//! IDS modules are organized by **business domain**, not by implementation technology.
//! - `model.rs` - EmbeddingModel trait (core interface for all embedding providers)
//! - `service.rs` - EmbeddingService (service wrapper with fallback)
//! - `config.rs` - Configuration types
//! - `error.rs` - Error types

pub use self::config::{EmbeddingConfig, EmbeddingProviderConfig, FallbackConfig};
pub use self::error::{EmbeddingError, EmbeddingResult};
pub use self::model::EmbeddingModel;
pub use self::service::EmbeddingService;

pub mod config;
pub mod error;
pub mod model;
pub mod service;