//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-core crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Organization
//!
//! IDS modules are organized by **business domain**, not by implementation technology.
//!
//! ### 新接口（编排层）
//! - `orchestrator.rs` - Orchestrator trait and SessionState
//! - `capability.rs` - Capability trait and Registry
//! - `event.rs` - Unified event model
//! - `task.rs` - Task contract and TaskResult
//! - `memory_gateway.rs` - Memory read/write boundary
//!
//! ### 旧接口（逐步淘汰）
//! - `agent.rs` - Agent runner interface
//! - `conversation.rs` - Conversation management interface
//! - `config.rs` - Configuration interface
//! - `model_router.rs` - Model routing interface
//! - `prompt_builder.rs` - Prompt building interface
//! - `context_engine.rs` - Context engine interface
//! - `goal_judge.rs` - Goal judgment interface

pub use self::agent::*;
pub use self::conversation::*;
pub use self::config::*;
pub use self::model_router::*;
pub use self::prompt_builder::*;
pub use self::context_engine::*;
pub use self::goal_judge::*;

pub use self::event::*;
pub use self::capability::*;
pub use self::orchestrator::*;
pub use self::task::*;
pub use self::memory_gateway::*;

pub mod agent;
pub mod conversation;
pub mod config;
pub mod model_router;
pub mod prompt_builder;
pub mod context_engine;
pub mod goal_judge;

pub mod event;
pub mod capability;
pub mod orchestrator;
pub mod task;
pub mod memory_gateway;
