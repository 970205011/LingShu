#![allow(clippy::result_large_err)]
#![allow(hidden_glob_reexports)]

//! # lingshu-sdk-core
//!
//! Stable facade between the Lingshu agent runtime and language-specific SDKs.
//!
//! This crate provides a **semver-stable** API surface that wraps the internal
//! `lingshu-core`, `lingshu-tools`, and `lingshu-state` crates. All foreign
//! bindings (PyO3, napi-rs) depend on this crate rather than on internals directly,
//! so internal refactors do not break downstream SDKs.
//!
//! # Quick Start (Rust)
//!
//! ```rust,no_run
//! use lingshu_sdk_core::{SdkAgent, SdkConfig, SdkError};
//!
//! # async fn example() -> Result<(), SdkError> {
//! let agent = SdkAgent::new("anthropic/claude-sonnet-4")?;
//! let reply = agent.chat("What is Lingshu?").await?;
//! println!("{reply}");
//! # Ok(())
//! # }
//! ```

pub mod ids;
pub use ids::*;

pub(crate) mod agent;
pub(crate) mod config;
pub(crate) mod convert;
pub(crate) mod error;
pub(crate) mod memory;
pub(crate) mod session;
pub(crate) mod tools;
pub(crate) mod types;