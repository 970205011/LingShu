//! # Goal Judge IDS
//!
//! Goal judgment interface.
//!
//! This module defines the **business contract** for goal evaluation.
//! Implementation details live in `app/`.

pub use crate::goal_judge::{GoalJudgeVerdict, resolve_goal_judge_provider_and_model, parse_judge_response};
