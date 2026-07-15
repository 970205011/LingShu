//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-core crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Organization
//!
//! IDS modules are organized by **business domain**, not by implementation technology.
//! - `agent.rs` - Agent runner interface
//! - `conversation.rs` - Conversation management interface
//! - `config.rs` - Configuration interface
//! - `model_router.rs` - Model routing interface
//! - `prompt_builder.rs` - Prompt building interface
//! - `context_engine.rs` - Context engine interface
//! - `goal_judge.rs` - Goal judgment interface

pub use self::agent::AgentRunner;
pub use self::conversation::ConversationManager;
pub use self::config::LingshuConfig;
pub use self::model_router::ModelRouter;
pub use self::prompt_builder::PromptBuilder;
pub use self::context_engine::ContextEngine;
pub use self::goal_judge::GoalJudge;

pub mod agent;
pub mod conversation;
pub mod config;
pub mod model_router;
pub mod prompt_builder;
pub mod context_engine;
pub mod goal_judge;