//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-core crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Organization
//!
//! IDS modules are organized by **business domain**, not by implementation technology.

pub use self::agent::*;
pub use self::completion_assessor::*;
pub use self::compression::*;
pub use self::config::*;
pub use self::context_engine::*;
pub use self::context_references::*;
pub use self::conversation::*;
pub use self::gateway_home::*;
pub use self::goal_judge::*;
pub use self::goals::*;
pub use self::kanban::*;
pub use self::llm::*;
pub use self::local_provider_policy::*;
pub use self::model_discovery::*;
pub use self::model_router::*;
pub use self::model_transfer::*;
pub use self::orchestration::*;
pub use self::prompt_builder::*;
pub use self::replay_evaluator::*;
pub use self::session_handoff::*;
pub use self::state_snapshot::*;
pub use self::steering::*;
pub use self::subagent::*;

pub mod agent;
pub mod completion_assessor;
pub mod compression;
pub mod config;
pub mod context_engine;
pub mod context_references;
pub mod conversation;
pub mod gateway_home;
pub mod goal_judge;
pub mod goals;
pub mod kanban;
pub mod llm;
pub mod local_provider_policy;
pub mod model_discovery;
pub mod model_router;
pub mod model_transfer;
pub mod orchestration;
pub mod prompt_builder;
pub mod replay_evaluator;
pub mod session_handoff;
pub mod state_snapshot;
pub mod steering;
pub mod subagent;