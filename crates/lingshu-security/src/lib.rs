#![allow(dead_code)]

//! # lingshu-security
//!
//! Security primitives for the Lingshu agent.
//!
//! ## Public API
//!
//! **Recommended**: Use the `ids` module for all external interactions:
//! ```rust
//! use lingshu_security::ids::*;
//! ```

#![deny(clippy::unwrap_used)]

pub mod ids;
pub use ids::*;

pub(crate) mod app;

pub fn validate_header_value(value: &str) -> Result<(), &'static str> {
    if value.contains('\r') || value.contains('\n') {
        return Err("header value contains CRLF");
    }
    if value.contains('\0') {
        return Err("header value contains null byte");
    }
    Ok(())
}