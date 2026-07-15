//! # Mutations IDS
//!
//! File mutation types and helpers.
//!
//! This module defines the **business contract** for file mutations.
//! Implementation details live in `app/`.

pub use crate::mutations::{
    MutationKind, MutationRecord, MutationTurnState, extract_file_mutation_targets,
    file_mutation_result_landed, render_failure_footer, render_success_footer,
    render_success_footer_width,
};