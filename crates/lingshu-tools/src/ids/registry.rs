//! # Tool Registry IDS
//!
//! ToolHandler trait, ToolRegistry, ToolContext, and SubAgentRunner.
//!
//! This module defines the **business contract** for tool registration and execution.
//! Implementation details live in `app/`.

pub use crate::registry::{
    ApprovalRequest, ApprovalResponse, ClarifyRequest, DelegationEvent, GatewaySender,
    SubAgentResult, SubAgentRunRequest, SubAgentRunner, ToolContext, ToolHandler,
    ToolInventoryEntry, ToolProgressUpdate, ToolRegistry, MAX_CLARIFY_CHOICES,
    annotate_llm_definitions_for_local_turn, normalize_json_schema, to_llm_definitions,
};