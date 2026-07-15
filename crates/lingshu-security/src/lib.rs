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
//!
//! ## Architecture
//!
//! ```text
//!   lingshu-security
//!   ├── src/
//!   │   ├── ids/              — Public interface definitions (IDS)
//!   │   │   ├── approval.rs   — ApprovalPolicy contract
//!   │   │   ├── command.rs    — CommandScanner contract
//!   │   │   ├── injection.rs  — Prompt injection contract
//!   │   │   ├── normalize.rs  — Input normalization contract
//!   │   │   ├── path.rs       — Path security contract
//!   │   │   ├── redact.rs     — Secret redaction contract
//!   │   │   └── url.rs        — URL security contract
//!   │   ├── app/              — Internal implementation
//!   │   │   ├── approval.rs
//!   │   │   ├── command_scan.rs
//!   │   │   ├── injection.rs
//!   │   │   ├── normalize.rs
//!   │   │   ├── path_jail.rs
//!   │   │   ├── path_policy.rs
//!   │   │   ├── proxy.rs
//!   │   │   ├── redact.rs
//!   │   │   ├── url_safety.rs
//!   │   │   ├── url_validation.rs
//!   │   │   └── website_policy.rs
//!   │   └── lib.rs            — Minimal entry point
//!   ├── tests/                — Acceptance tests
//!   └── README.md             — Module charter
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