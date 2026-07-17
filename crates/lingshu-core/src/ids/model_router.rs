//! # Model Router IDS
//!
//! Model routing interface.
//!
//! This module defines the **business contract** for model selection and routing.
//! Implementation details live in `app/`.

pub use crate::model_router::{RoutingThresholds, TurnRoute, classify_message, resolve_turn_route, fallback_route};
