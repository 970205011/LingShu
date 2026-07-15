//! # lingshu-llm
//!
//! 统一的 LLM 调用抽象层，底层基于 `async-openai`。
//!
//! ## Public API
//!
//! **Recommended**: Use the `ids` module for all external interactions:
//! ```rust
//! use lingshu_llm::ids::*;
//! ```
//!
//! ## Architecture
//!
//! ```text
//!   lingshu-llm
//!   ├── src/
//!   │   ├── ids/              — Public interface definitions (IDS)
//!   │   │   ├── client.rs     — LLM client contract
//!   │   │   ├── config.rs     — Configuration contract
//!   │   │   ├── model.rs      — Model catalog contract
//!   │   │   ├── types.rs      — Shared types contract
//!   │   │   └── traits.rs     — Core traits contract
//!   │   ├── client.rs         — Internal implementation
//!   │   ├── config.rs         — Internal implementation
//!   │   ├── discovery.rs      — Internal implementation
//!   │   ├── error.rs          — Internal implementation
//!   │   ├── fallback.rs       — Internal implementation
//!   │   ├── imagegen.rs       — Internal implementation
//!   │   ├── model_catalog.rs  — Internal implementation
//!   │   ├── model_cost_guard.rs — Internal implementation
//!   │   ├── pricing.rs        — Internal implementation
//!   │   ├── provider/         — Provider implementations
//!   │   ├── traits.rs         — Internal implementation
//!   │   ├── types.rs          — Internal implementation
//!   │   └── lib.rs            — Minimal entry point
//!   ├── tests/                — Acceptance tests
//!   └── README.md             — Module charter
//! ```

pub mod ids;

pub mod client;
pub mod config;
pub mod discovery;
pub mod error;
pub mod fallback;
pub mod imagegen;
pub mod model_catalog;
pub mod model_cost_guard;
pub mod pricing;
pub mod provider;
pub mod traits;
pub mod types;

pub use client::*;
pub use config::*;
pub use discovery::*;
pub use error::*;
pub use fallback::*;
pub use imagegen::*;
pub use model_catalog::*;
pub use model_cost_guard::*;
pub use pricing::*;
pub use provider::*;
pub use traits::*;
pub use types::*;
