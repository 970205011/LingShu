//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-lsp crate.

pub use self::gate::EdgecrabLspGate;
pub use self::manager::{LspRuntime, runtime_for_ctx};
pub use self::diagnostics::DiagnosticCache;
pub use self::error::LspError;

pub mod gate;
pub mod manager;
pub mod diagnostics;
pub mod error;