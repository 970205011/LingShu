//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-sdk-core crate.

pub use self::agent::{SdkAgent, SdkAgentBuilder, SessionExport};
pub use self::config::SdkConfig;
pub use self::error::SdkError;
pub use self::memory::MemoryManager;
pub use self::session::SdkSession;
pub use self::tools::SdkToolRegistry;
pub use self::types::SdkModelCatalog;

pub mod agent;
pub mod config;
pub mod error;
pub mod memory;
pub mod session;
pub mod tools;
pub mod types;

pub use lingshu_core::{
    AgentBuilder, ApprovalChoice, ConversationResult, IsolatedAgentOptions, SessionSnapshot,
    StreamEvent, lingshu_home, ensure_lingshu_home,
};
pub use lingshu_types::{
    AgentError, Content, ContentPart, Cost, Message, OriginChat, Platform, Role, ToolCall,
    ToolError, ToolErrorRecord, ToolSchema, Usage,
};
pub use lingshu_state::{SessionRecord, SessionSearchHit, SessionStats, SessionSummary};
pub use lingshu_tools::{ToolContext, ToolHandler, create_provider_for_model};