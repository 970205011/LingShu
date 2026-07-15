//! # SurrealDB Backend IDS
//!
//! SurrealDB database management and lifecycle.

pub use crate::app::surreal_backend::{
    ensure_surreal_available, ensure_surreal_running, surreal_status, surreal_stop,
};
