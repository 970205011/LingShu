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
//!     ├── ids/                — Public interface definitions (IDS)
//!     │   ├── approval.rs     — ApprovalPolicy
//!     │   ├── command.rs      — scan_command
//!     │   ├── injection.rs    — check_injection
//!     │   ├── normalize.rs    — normalize_command
//!     │   ├── path.rs         — is_path_safe, validate_path
//!     │   ├── redact.rs       — redact_secrets
//!     │   └── url.rs          — is_url_safe, validate_url
//!     └── src/                — Internal implementations
//!         ├── approval.rs     — Approval policy engine
//!         ├── command_scan.rs — Command injection scanning
//!         ├── injection.rs    — Prompt injection detection
//!         ├── normalize.rs    — Input normalization
//!         ├── path_jail.rs    — Path traversal prevention
//!         ├── redact.rs       — Secret redaction
//!         └── url_safety.rs   — URL safety checking
//! ```

#![deny(clippy::unwrap_used)]

pub mod ids;
pub use ids::*;

// Legacy exports for backward compatibility
pub mod approval;
pub mod command_scan;
pub mod injection;
pub mod normalize;
pub mod path_jail;
pub mod path_policy;
pub mod proxy;
pub mod redact;
pub mod url_safety;
pub mod url_validation;
pub mod website_policy;

/// Re-export injection checks at crate root for convenience.
pub use injection::{check_injection, check_memory_content};

/// Check for CRLF injection in header values.
///
/// Returns `Err` if the value contains carriage return (`\r`), newline (`\n`),
/// or null bytes — all of which can be abused for HTTP header injection.
///
/// # Examples
/// ```
/// # use lingshu_security::validate_header_value;
/// assert!(validate_header_value("clean-value-123").is_ok());
/// assert!(validate_header_value("evil\r\nInjected: header").is_err());
/// assert!(validate_header_value("null\0byte").is_err());
/// ```
pub fn validate_header_value(value: &str) -> Result<(), &'static str> {
    if value.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0) {
        Err("header value contains CRLF or null byte")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crlf_clean_value_ok() {
        assert!(validate_header_value("session-abc-123").is_ok());
        assert!(validate_header_value("Bearer sk-abc").is_ok());
        assert!(validate_header_value("").is_ok());
    }

    #[test]
    fn crlf_injection_blocked() {
        assert!(validate_header_value("evil\r\nX-Injected: true").is_err());
        assert!(validate_header_value("evil\nX-Injected: true").is_err());
        assert!(validate_header_value("evil\rX-Injected: true").is_err());
    }

    #[test]
    fn crlf_null_byte_blocked() {
        assert!(validate_header_value("null\0byte").is_err());
    }

    #[test]
    fn crlf_unicode_ok() {
        // Unicode is fine — only raw control bytes are blocked
        assert!(validate_header_value("日本語-value").is_ok());
        assert!(validate_header_value("emoji-🧠").is_ok());
    }
}
