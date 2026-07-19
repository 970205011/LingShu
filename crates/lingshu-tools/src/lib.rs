//! # lingshu-tools
//!
//! Tool registry (`ToolHandler` trait), toolset composition, and all tool
//! implementations. Uses `inventory` crate for compile-time registration.
//!
//! ## Architecture
//!
//! ```text
//!   lingshu-tools
//!   ├── src/
//!   │   ├── ids/           — Public interface definitions (IDS)
//!   │   │   ├── registry.rs        — ToolHandler, ToolRegistry, ToolContext
//!   │   │   ├── config_ref.rs      — AppConfigRef
//!   │   │   ├── mutations.rs       — Mutation types
//!   │   │   ├── lsp_gate.rs        — LSP gate interface
//!   │   │   ├── process_table.rs   — Process management
//!   │   │   ├── artifact_spill.rs  — Artifact spill interface
//!   │   │   ├── toolsets.rs        — Toolset composition
//!   │   │   ├── tool_call_pipeline.rs
//!   │   │   ├── tool_argument_pipeline.rs
//!   │   │   └── tool_name_repair.rs
//!   │   ├── app/           — Internal implementation
//!   │   └── lib.rs         — Minimal entry point (pub use only)
//!   ├── tests/             — Acceptance tests
//!   └── README.md          — Module charter
//! ```

#![deny(clippy::unwrap_used)]
#![cfg_attr(test, allow(clippy::unwrap_used))]
#![allow(clippy::result_large_err)]
#![allow(hidden_glob_reexports)]
#![allow(unused_imports)]
#![allow(dead_code)]

pub mod ids;
pub(crate) mod app;

pub(crate) mod approval_runtime;
pub(crate) mod artifact_spill;
mod command_interaction;
pub(crate) mod config_ref;
pub(crate) mod delegation_state;
pub(crate) mod edit_contract;
pub(crate) mod execution_fs;
mod execution_tmp;
mod fuzzy_match;
mod local_pty;
mod kanban_gating;
pub(crate) mod lsp_gate;
#[cfg(target_os = "macos")]
mod macos_permissions;
#[cfg(not(target_os = "macos"))]
#[path = "macos_permissions_stub.rs"]
mod macos_permissions;
pub(crate) mod mutations;
pub(crate) mod mutation_turn_policy;
pub(crate) mod path_utils;
pub(crate) mod process_table;
pub(crate) mod provider_factory;
pub(crate) mod read_tracker;
pub(crate) mod recovery_catalog;
pub(crate) mod registry;
mod shell_syntax;
pub(crate) mod smart_approval;
mod subagent_ids;
pub(crate) mod tool_call_pipeline;
pub(crate) mod tool_argument_pipeline;
pub(crate) mod tool_name_repair;
pub(crate) mod tool_progress_tail;
pub(crate) mod tools;
pub(crate) mod toolsets;
pub(crate) mod vision_models;

/// Truncate `s` to at most `max_bytes` bytes, always stopping at a valid UTF-8
/// char boundary so that multi-byte / emoji characters are never split.
#[inline]
pub(crate) fn safe_truncate(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let boundary = (0..=max_bytes)
        .rev()
        .find(|&i| s.is_char_boundary(i))
        .unwrap_or(0);
    &s[..boundary]
}

pub use ids::*;

#[cfg(test)]
#[path = "tests/mod.rs"]
mod tests;



#[cfg(test)]
pub(crate) mod test_support {
    use std::path::Path;
    use std::sync::{Mutex, MutexGuard};

    use tempfile::TempDir;

    static LINGSHU_HOME_LOCK: Mutex<()> = Mutex::new(());

    pub(crate) struct TestEdgecrabHome {
        _guard: MutexGuard<'static, ()>,
        dir: TempDir,
        previous: Option<std::ffi::OsString>,
    }

    impl TestEdgecrabHome {
        pub(crate) fn new() -> Self {
            let guard = LINGSHU_HOME_LOCK.lock().expect("lock");
            let dir = TempDir::new().expect("tempdir");
            let previous = std::env::var_os("LINGSHU_HOME");
            // SAFETY: serialized by LINGSHU_HOME_LOCK for the guard lifetime.
            unsafe { std::env::set_var("LINGSHU_HOME", dir.path()) };
            Self {
                _guard: guard,
                dir,
                previous,
            }
        }

        pub(crate) fn path(&self) -> &Path {
            self.dir.path()
        }
    }

    impl Drop for TestEdgecrabHome {
        fn drop(&mut self) {
            match &self.previous {
                Some(previous) => {
                    // SAFETY: serialized by LINGSHU_HOME_LOCK for the guard lifetime.
                    unsafe { std::env::set_var("LINGSHU_HOME", previous) };
                }
                None => {
                    // SAFETY: serialized by LINGSHU_HOME_LOCK for the guard lifetime.
                    unsafe { std::env::remove_var("LINGSHU_HOME") };
                }
            }
        }
    }
}
