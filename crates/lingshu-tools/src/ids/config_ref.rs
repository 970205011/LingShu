//! # Config Ref IDS
//!
//! Lightweight config reference for tool context.
//!
//! This module defines the **business contract** for tool configuration.
//! Implementation details live in `app/`.

pub use crate::config_ref::{
    AppConfigRef, LspServerConfigRef, WebSearchBackendConfigRef, WebSearchConfigRef,
    WebToolsConfigRef, resolve_lingshu_home,
};