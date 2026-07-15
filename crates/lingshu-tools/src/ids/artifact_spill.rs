//! # Artifact Spill IDS
//!
//! Artifact spill interface.
//!
//! This module defines the **business contract** for artifact spill.
//! Implementation details live in `app/`.

pub use crate::artifact_spill::{
    SpillConfig, SpillOutcome, SpillSequence, SpillWritten, WEB_EXTRACT_INLINE_BYTES,
    WEB_SEARCH_INLINE_BYTES,
};