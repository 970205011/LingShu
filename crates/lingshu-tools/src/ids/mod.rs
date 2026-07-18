//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-tools crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Organization
//!
//! IDS modules are organized by **business domain**, not by implementation technology.

pub use self::registry::*;
pub use self::config_ref::*;
pub use self::mutations::*;
pub use self::lsp_gate::*;
pub use self::process_table::*;
pub use self::artifact_spill::*;
pub use self::toolsets::*;
pub use self::tool_call_pipeline::*;
pub use self::tool_argument_pipeline::*;
pub use self::tool_name_repair::*;
pub use self::exports::*;
pub use self::path_utils::*;
pub use self::read_tracker::*;
pub use self::recovery_catalog::*;
pub use self::vision_models::*;
pub use self::delegation_state::*;
pub use self::edit_contract::*;
pub use self::tool_progress_tail::*;
pub use self::mutation_turn_policy::*;

pub use lingshu_skills::ids as skills;

pub mod registry;
pub mod config_ref;
pub mod mutations;
pub mod lsp_gate;
pub mod process_table;
pub mod artifact_spill;
pub mod toolsets;
pub mod tool_call_pipeline;
pub mod tool_argument_pipeline;
pub mod tool_name_repair;
pub mod path_utils;
pub mod read_tracker;
pub mod recovery_catalog;
pub mod vision_models;
pub mod delegation_state;
pub mod edit_contract;
pub mod tool_progress_tail;
pub mod mutation_turn_policy;
pub(crate) mod exports;

pub mod test_support;