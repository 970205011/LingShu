use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use lingshu_tools::config_ref::resolve_lingshu_home;

const MCP_TOKENS_DIR: &str = "mcp-tokens";
const OAUTH_EXPIRY_SKEW_SECS: u64 = 60;

fn sanitize_server_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let clean = clean.trim_matches('-').to_lowercase();
    if clean.is_empty() {
        "unnamed".to_string()
    } else {
        clean.chars().take(60).collect()
    }
}

fn mcp_tokens_dir() -> Option<PathBuf> {
    Some(resolve_lingshu_home().join(MCP_TOKENS_DIR))
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct StoredMcpToken {
    pub access_token: String,
    #[serde(default)]
    pub token_type: Option<String>,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_at_epoch_secs: Option<u64>,
}

fn token_file_path(server_name: &str) -> Option<PathBuf> {
    mcp_tokens_dir().map(|dir| dir.join(format!("{}.json", sanitize_server_name(server_name))))
}

pub fn read_mcp_token_record(server_name: &str) -> Option<StoredMcpToken> {
    let file = token_file_path(server_name)?;
    if !file.is_file() {
        return None;
    }
    let content = std::fs::read_to_string(&file).ok()?;
    serde_json::from_str(&content).ok()
}

pub(crate) fn write_mcp_token_record(server_name: &str, token: &StoredMcpToken) -> std::io::Result<()> {
    let dir = mcp_tokens_dir().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Cannot determine home directory",
        )
    })?;
    std::fs::create_dir_all(&dir)?;
    let file = dir.join(format!("{}.json", sanitize_server_name(server_name)));
    let payload = serde_json::to_vec(token)?;
    std::fs::write(&file, payload)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

fn current_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs()
}

pub fn token_is_fresh(token: &StoredMcpToken) -> bool {
    token
        .expires_at_epoch_secs
        .is_none_or(|expiry| expiry > current_epoch_secs() + OAUTH_EXPIRY_SKEW_SECS)
}

pub fn read_mcp_token(server_name: &str) -> Option<String> {
    read_mcp_token_record(server_name).map(|token| token.access_token)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpStoredTokenStatus {
    pub has_access_token: bool,
    pub has_refresh_token: bool,
    pub expires_at_epoch_secs: Option<u64>,
}

pub fn read_mcp_token_status(server_name: &str) -> Option<McpStoredTokenStatus> {
    let token = read_mcp_token_record(server_name)?;
    Some(McpStoredTokenStatus {
        has_access_token: !token.access_token.trim().is_empty(),
        has_refresh_token: token
            .refresh_token
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty()),
        expires_at_epoch_secs: token.expires_at_epoch_secs,
    })
}

pub fn write_mcp_token(server_name: &str, token: &str) -> std::io::Result<()> {
    let existing = read_mcp_token_record(server_name).unwrap_or_default();
    write_mcp_token_record(
        server_name,
        &StoredMcpToken {
            access_token: token.to_string(),
            token_type: existing.token_type.or(Some("Bearer".into())),
            refresh_token: existing.refresh_token,
            expires_at_epoch_secs: None,
        },
    )
}

pub fn write_mcp_refresh_token(server_name: &str, refresh_token: &str) -> std::io::Result<()> {
    let mut existing = read_mcp_token_record(server_name).unwrap_or_default();
    existing.refresh_token = Some(refresh_token.to_string());
    if existing.token_type.is_none() {
        existing.token_type = Some("Bearer".into());
    }
    write_mcp_token_record(server_name, &existing)
}

pub fn write_mcp_oauth_token(
    server_name: &str,
    access_token: &str,
    refresh_token: Option<&str>,
    expires_at_epoch_secs: Option<u64>,
) -> std::io::Result<()> {
    let mut existing = read_mcp_token_record(server_name).unwrap_or_default();
    existing.access_token = access_token.to_string();
    existing.token_type = Some("Bearer".into());
    if let Some(refresh_token) = refresh_token {
        existing.refresh_token = Some(refresh_token.to_string());
    }
    existing.expires_at_epoch_secs = expires_at_epoch_secs;
    write_mcp_token_record(server_name, &existing)
}

pub fn remove_mcp_token(server_name: &str) {
    if let Some(dir) = mcp_tokens_dir() {
        let _ =
            std::fs::remove_file(dir.join(format!("{}.json", sanitize_server_name(server_name))));
    }
}