//! # Tool Name Repair IDS
//!
//! Tool name resolution and repair.
//!
//! This module defines the **business contract** for tool name handling.
//! Implementation details live in `app/`.

pub use crate::tool_name_repair::{ResolvedToolName, fuzzy_match_tool_name, repair_tool_name, resolve_tool_call_name};