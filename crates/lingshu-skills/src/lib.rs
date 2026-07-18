//! # lingshu-skills
//!
//! Skill discovery, bundles, approval, and curator subsystem.
//!
//! ## Public API
//!
//! **Recommended**: Use the `ids` module for all external interactions:
//! ```rust
//! use lingshu_skills::ids::*;
//! ```
//!
//! ## Architecture
//!
//! ```text
//!   lingshu-skills
//!   ├── src/
//!   │   ├── ids/              — Public interface definitions (IDS)
//!   │   ├── skills/           — Internal implementation
//!   │   └── lib.rs            — Minimal entry point
//!   └── tests/                — Acceptance tests
//! ```

pub mod ids;
pub use ids::*;

pub(crate) mod skills;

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
                    unsafe { std::env::set_var("LINGSHU_HOME", previous) };
                }
                None => {
                    unsafe { std::env::remove_var("LINGSHU_HOME") };
                }
            }
        }
    }
}
