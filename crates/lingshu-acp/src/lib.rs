//! # lingshu-acp
//!
//! ACP (Agent Communication Protocol) server for IDE integration.
//!
//! WHY ACP: Editors (VS Code, Zed, JetBrains) communicate with Lingshu
//! via the Agent Communication Protocol — a JSON-RPC 2.0 protocol over
//! stdio. This crate implements the server side.
//!
//! ```text
//! ┌──────────┐   JSON-RPC/stdio   ┌──────────────┐
//! │  Editor  │ ◄─────────────────► │ lingshu-acp │
//! │          │                     │   ├ protocol  │ ← wire types
//! │  VS Code │                     │   ├ session   │ ← session mgr
//! │  Zed     │                     │   ├ permission│ ← approval bridge
//! │  JBrains │                     │   └ server    │ ← dispatch loop
//! └──────────┘                     └──────────────┘
//! ```

#![deny(clippy::unwrap_used)]
#![allow(hidden_glob_reexports)]

pub mod ids;
pub use ids::*;

pub(crate) mod permission;
pub(crate) mod protocol;
pub(crate) mod server;
pub(crate) mod session;
