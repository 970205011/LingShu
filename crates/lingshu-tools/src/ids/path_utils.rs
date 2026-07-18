//! # Path Utils IDS
//!
//! Path jail utilities for read/write operations.
//!
//! This module defines the **business contract** for path security.
//! Implementation details live in `path_utils.rs`.

pub use crate::path_utils::{jail_read_path, jail_write_path};
