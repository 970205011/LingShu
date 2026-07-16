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

pub mod path_policy {
    pub use crate::ids::path::{PathPolicy, PathPolicyError};
}

pub mod path_jail {
    pub use crate::ids::path::resolve_safe_path;
}

pub mod command_scan {
    pub use crate::ids::command::CommandScanner;
}

pub mod url_validation {
    pub use crate::ids::url::{validate_outbound_url, UrlValidationError};
}

pub mod url_safety {
    pub use crate::ids::url::{build_ssrf_safe_client, build_ssrf_safe_client_with_proxy, is_safe_url};
}

pub mod proxy {
    pub use crate::app::proxy::{apply_proxy_to_builder, resolve_proxy_url};
}

pub mod website_policy {
    pub use crate::app::website_policy::{
        invalidate_cache, load_website_blocklist, check_website_access,
        BlockRule, WebsiteBlockPolicy, WebsiteBlockInfo, WebsitePolicyError,
    };
}

pub fn validate_header_value(value: &str) -> Result<(), &'static str> {
    if value.contains('\r') || value.contains('\n') {
        return Err("header value contains CRLF");
    }
    if value.contains('\0') {
        return Err("header value contains null byte");
    }
    Ok(())
}