//! # URL Security IDS
//!
//! URL safety checking and SSRF prevention.

pub use crate::url_safety::{build_ssrf_safe_client, build_ssrf_safe_client_with_proxy, is_safe_url};
pub use crate::url_validation::{validate_outbound_url, UrlValidationError};
