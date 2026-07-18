//! # Edit Contract IDS
//!
//! File mutation payload limits and enforcement.
//!
//! This module defines the **business contract** for edit limits.
//! Implementation details live in `edit_contract.rs`.

pub use crate::edit_contract::{
    DEFAULT_MAX_MUTATION_PAYLOAD_BYTES, DEFAULT_MAX_MUTATION_PAYLOAD_KIB,
    enforce_apply_patch_payload_limit, enforce_patch_payload_limit,
    enforce_write_payload_limit,
};
