//! # Delegation State IDS
//!
//! Process-wide delegation spawn controls.
//!
//! This module defines the **business contract** for delegation state.
//! Implementation details live in `delegation_state.rs`.

pub use crate::delegation_state::{
    is_spawn_paused, set_spawn_paused, spawn_blocked_message, toggle_spawn_paused,
};
