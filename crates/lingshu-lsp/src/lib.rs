#![deny(clippy::unwrap_used)]
#![cfg_attr(test, allow(clippy::unwrap_used))]
#![allow(hidden_glob_reexports)]

pub mod ids;
pub use ids::*;

pub(crate) mod capability;
pub(crate) mod config;
pub(crate) mod delta;
pub(crate) mod diagnostics;
pub(crate) mod edit;
pub(crate) mod enrichment;
pub(crate) mod error;
pub(crate) mod gate;
pub(crate) mod manager;
pub(crate) mod position;
pub(crate) mod protocol;
pub(crate) mod range_shift;
pub(crate) mod render;
pub(crate) mod sync;
pub(crate) mod tools;