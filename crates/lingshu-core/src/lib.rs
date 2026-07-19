#![allow(hidden_glob_reexports)]

pub mod ids;
pub use ids::*;

pub(crate) mod agent;
pub(crate) mod auxiliary_model;
pub(crate) mod completion_assessor;
pub(crate) mod compression;
pub(crate) mod config;
pub use config::DisplayConfig;
pub(crate) mod context_engine;
pub(crate) mod context_references;
pub(crate) mod conversation;

pub(crate) mod gateway_home;
pub(crate) mod goal_judge;
pub(crate) mod goals;
pub(crate) mod kanban;
pub(crate) mod local_provider_policy;
pub(crate) mod model_discovery;
pub(crate) mod model_router;
pub(crate) mod model_transfer;
pub(crate) mod multimodal_tool_content;
pub(crate) mod prompt_builder;
pub(crate) mod session_handoff;
pub(crate) mod shadow_judge;
pub(crate) mod state_snapshot;
pub(crate) mod steering;
pub(crate) mod sub_agent_runner;
pub(crate) mod subagent_registry;
pub(crate) mod tool_result_spill;

#[inline]
pub fn safe_truncate(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let boundary = (0..=max_bytes)
        .rev()
        .find(|&i| s.is_char_boundary(i))
        .unwrap_or(0);
    &s[..boundary]
}

#[inline]
pub fn safe_char_start(s: &str, start_bytes: usize) -> usize {
    if start_bytes >= s.len() {
        return s.len();
    }
    (start_bytes..=s.len())
        .find(|&i| s.is_char_boundary(i))
        .unwrap_or(s.len())
}