//! # Tool Call Pipeline IDS
//!
//! Tool call preparation and validation.
//!
//! This module defines the **business contract** for tool call handling.
//! Implementation details live in `app/`.

pub use crate::tool_call_pipeline::{
    PreparedToolCall, UnknownToolBatchOutcome, MAX_INVALID_TOOL_RETRIES,
    classify_unknown_tool_batch, is_tool_registered, log_pipeline_activated,
    normalize_incoming_tool_call, prepare_tool_call, repair_tool_call_arguments_for_api,
    sanitize_assistant_tool_calls_for_api, unknown_tool_error_response, unknown_tool_names,
};