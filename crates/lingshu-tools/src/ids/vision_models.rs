//! # Vision Models IDS
//!
//! Vision model normalization and capability policy.
//!
//! This module defines the **business contract** for vision model support.
//! Implementation details live in `vision_models.rs`.

pub use crate::vision_models::{
    model_supports_vision, parse_provider_model_spec, vision_support_level, VisionSupportLevel,
};
