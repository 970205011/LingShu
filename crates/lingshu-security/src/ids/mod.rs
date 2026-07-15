//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-security crate.
//! All external consumers should only use types and functions exported from here.

pub use self::approval::{ApprovalMode, ApprovalPolicy};
pub use self::command::CommandScanner;
pub use self::injection::{check_injection, check_memory_content};
pub use self::normalize::normalize_command;
pub use self::path::{PathPolicy, resolve_safe_path};
pub use self::redact::SecretRedactor;
pub use self::url::{build_ssrf_safe_client, build_ssrf_safe_client_with_proxy, is_safe_url, validate_outbound_url, UrlValidationError};
pub use crate::validate_header_value;

pub mod approval;
pub mod command;
pub mod injection;
pub mod normalize;
pub mod path;
pub mod redact;
pub mod url;