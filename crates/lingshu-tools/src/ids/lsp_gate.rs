//! # LSP Gate IDS
//!
//! LSP gate interface.
//!
//! This module defines the **business contract** for LSP integration.
//! Implementation details live in `app/`.

pub use crate::lsp_gate::{
    LspEditContext, LspGate, LspWriteHook, ToolDiagnostic, attach_post_write_diagnostics,
};