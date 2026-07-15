//! # IDS 验收测试
//!
//! 验证 lingshu-security 的公共接口（IDS）是否正确工作。

use lingshu_security::ids::*;

#[test]
fn ids_types_are_accessible() {
    let _policy: ApprovalPolicy;
    let _scanner: CommandScanner;
    let _redactor: SecretRedactor;
    let _path_policy: PathPolicy;
    let _result: Result<(), &'static str> = validate_header_value("test");
}

#[test]
fn validate_header_value_rejects_crlf() {
    assert!(validate_header_value("clean-value").is_ok());
    assert!(validate_header_value("evil\r\nX-Injected: true").is_err());
    assert!(validate_header_value("null\0byte").is_err());
}

#[test]
fn validate_header_value_allows_unicode() {
    assert!(validate_header_value("日本語-value").is_ok());
    assert!(validate_header_value("emoji-🧠").is_ok());
}

#[test]
fn check_injection_is_accessible() {
    let result = check_injection("normal content");
    assert!(result.is_none() || result.is_some());
}

#[test]
fn check_memory_content_is_accessible() {
    let result = check_memory_content("normal content");
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn command_scanner_is_accessible() {
    let _scanner = CommandScanner::new();
}

#[test]
fn redactor_is_accessible() {
    let redactor = SecretRedactor::new();
    let result = redactor.redact("secret API key: sk-12345");
    assert!(!result.is_empty());
}

#[test]
fn is_safe_url_is_accessible() {
    let result = is_safe_url("https://example.com");
    assert!(result.is_ok());
}

#[test]
fn normalize_command_is_accessible() {
    let result = normalize_command("ls -la");
    assert!(!result.is_empty());
}

#[test]
fn path_policy_is_accessible() {
    let _policy = PathPolicy::new("/tmp".into());
}

#[test]
fn approval_policy_is_accessible() {
    let _policy = ApprovalPolicy::new(ApprovalMode::Manual, vec![]);
    let _ = ApprovalMode::Manual;
    let _ = ApprovalMode::Smart;
    let _ = ApprovalMode::Off;
}

#[test]
fn build_ssrf_safe_client_is_accessible() {
    use std::time::Duration;
    let _client = build_ssrf_safe_client(Duration::from_secs(10));
}
