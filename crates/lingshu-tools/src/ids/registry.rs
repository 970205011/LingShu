//! # Tool Registry IDS
//!
//! ToolHandler trait, ToolRegistry, ToolContext, and SubAgentRunner.
//!
//! This module defines the **business contract** for tool registration and execution.
//! Implementation details live in `app/`.

pub use crate::registry::{
    ApprovalRequest, ApprovalResponse, ClarifyRequest, DelegationEvent, SubAgentResult,
    SubAgentRunRequest, SubAgentRunner, ToolContext, ToolHandler, ToolProgressUpdate, ToolRegistry,
    MAX_CLARIFY_CHOICES, to_llm_definitions,
};