//! # Toolsets IDS
//!
//! Toolset composition.
//!
//! This module defines the **business contract** for toolset management.
//! Implementation details live in `app/`.

pub use crate::toolsets::{
    ACP_TOOLS, CORE_TOOLS, LSP_TOOLS, MCP_EXTENDED_TOOLS, MOA_TOOLS, acp_tools,
    resolve_active_toolsets, resolve_alias, toolset_enabled, contains_all_sentinel,
    ensure_literal_toolset_enabled, tool_enabled, ToolsetEnableSync,
};