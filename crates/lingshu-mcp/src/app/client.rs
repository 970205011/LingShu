use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout};
use tokio::sync::Mutex;

use crate::ids::protocol::*;
use crate::ids::client::McpError;
use crate::app::auth::{HttpAuthState, OAuthConfig, StoredMcpToken, token_is_fresh, read_mcp_token_record, write_mcp_token_record, read_mcp_token};

static REQUEST_ID: AtomicU64 = AtomicU64::new(1);

fn next_request_id() -> u64 {
    REQUEST_ID.fetch_add(1, Ordering::Relaxed)
}

struct HttpMcpConnection {
    server_name: String,
    url: String,
    auth: HttpAuthState,
    headers: HashMap<String, String>,
    client: reqwest::Client,
}

#[derive(Debug, Default, Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
    #[serde(default)]
    token_type: Option<String>,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: Option<serde_json::Value>,
}

impl HttpMcpConnection {
    async fn connect(
        server_name: &str,
        url: &str,
        auth: HttpAuthState,
        headers: HashMap<String, String>,
        timeout_secs: u64,
        connect_timeout_secs: u64,
    ) -> Result<Self, McpError> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(timeout_secs))
            .connect_timeout(std::time::Duration::from_secs(connect_timeout_secs))
            .build()
            .map_err(|e| McpError::ConnectionFailed(format!("Failed to create HTTP client: {e}")))?;

        let conn = Self {
            server_name: server_name.to_string(),
            url: url.to_string(),
            auth,
            headers,
            client,
        };

        let init_req = json!({
            "jsonrpc": "2.0",
            "id": next_request_id(),
            "method": RPC_METHOD_INITIALIZE,
            "params": {
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": {
                    "name": "lingshu",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        });
        let mut conn = conn;
        conn.post_rpc(init_req).await?;

        Ok(conn)
    }

    fn request_builder(
        &self,
        body: serde_json::Value,
        bearer_token: Option<&str>,
    ) -> reqwest::RequestBuilder {
        let mut req = self
            .client
            .post(&self.url)
            .header("Content-Type", "application/json")
            .json(&body);
        if let Some(token) = bearer_token {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        for (k, v) in &self.headers {
            req = req.header(k.as_str(), v.as_str());
        }
        req
    }

    async fn post_rpc(&mut self, body: serde_json::Value) -> Result<serde_json::Value, McpError> {
        match self.post_rpc_once(body.clone()).await {
            Ok(value) => Ok(value),
            Err(err)
                if matches!(&err, McpError::ExecutionFailed(message) if message.contains("status 401"))
                    && self.auth.can_refresh() =>
            {
                self.auth.invalidate_access_token();
                self.post_rpc_once(body).await
            }
            Err(err) => Err(err),
        }
    }

    async fn post_rpc_once(
        &mut self,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, McpError> {
        let bearer_token = self.ensure_bearer_token().await?;
        let resp = self
            .request_builder(body, bearer_token.as_deref())
            .send()
            .await
            .map_err(|e| McpError::ConnectionFailed(format!("HTTP MCP request failed: {e}")))?;

        let status = resp.status();
        if !status.is_success() {
            return Err(McpError::ExecutionFailed(format!("HTTP MCP server returned status {status}")));
        }

        let val: serde_json::Value = resp.json().await.map_err(|e| McpError::ExecutionFailed(format!("Invalid JSON from HTTP MCP server: {e}")))?;

        if let Some(err) = val.get("error") {
            let msg = err
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("unknown MCP error");
            return Err(McpError::RpcError(msg.to_string()));
        }

        Ok(val.get("result").cloned().unwrap_or(json!(null)))
    }

    async fn rpc_call(
        &mut self,
        method: &str,
        params: serde_json::Value,
    ) -> Result<serde_json::Value, McpError> {
        let body = json!({
            "jsonrpc": "2.0",
            "id": next_request_id(),
            "method": method,
            "params": params
        });
        self.post_rpc(body).await
    }

    async fn ensure_bearer_token(&mut self) -> Result<Option<String>, McpError> {
        match &mut self.auth {
            HttpAuthState::None => Ok(None),
            HttpAuthState::StaticBearer(token) => Ok(token.clone()),
            HttpAuthState::OAuth { config, token } => {
                if token.as_ref().is_some_and(token_is_fresh) {
                    return Ok(token.as_ref().map(|token| token.access_token.clone()));
                }

                let refreshed =
                    fetch_oauth_token(&self.client, &self.server_name, config, token.as_ref())
                        .await?;
                let access_token = refreshed.access_token.clone();
                *token = Some(refreshed);
                Ok(Some(access_token))
            }
        }
    }
}

fn parse_expires_in_secs(value: &serde_json::Value) -> Option<u64> {
    if let Some(secs) = value.as_u64() {
        return Some(secs);
    }
    value.as_str()?.trim().parse().ok()
}

fn current_epoch_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or(std::time::Duration::ZERO)
        .as_secs()
}

async fn fetch_oauth_token(
    client: &reqwest::Client,
    server_name: &str,
    config: &OAuthConfig,
    cached_token: Option<&StoredMcpToken>,
) -> Result<StoredMcpToken, McpError> {
    let refresh_token = cached_token
        .and_then(|token| token.refresh_token.clone())
        .or_else(|| config.refresh_token.clone());

    let grant = match config.grant_type {
        crate::app::auth::OAuthGrantType::Auto => {
            if refresh_token.is_some() {
                crate::app::auth::OAuthGrantType::RefreshToken
            } else {
                crate::app::auth::OAuthGrantType::ClientCredentials
            }
        }
        crate::app::auth::OAuthGrantType::DeviceCode | crate::app::auth::OAuthGrantType::AuthorizationCode => {
            if refresh_token.is_some() {
                crate::app::auth::OAuthGrantType::RefreshToken
            } else {
                return Err(McpError::ExecutionFailed(format!(
                    "OAuth server '{server_name}' requires an interactive login before Lingshu can obtain an access token."
                )));
            }
        }
        other => other,
    };

    let mut params: Vec<(String, String)> = config
        .extra_params
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();

    match grant {
        crate::app::auth::OAuthGrantType::ClientCredentials => {
            params.push(("grant_type".into(), "client_credentials".into()));
        }
        crate::app::auth::OAuthGrantType::RefreshToken => {
            let refresh_token = refresh_token.ok_or_else(|| McpError::ExecutionFailed(format!(
                "OAuth refresh_token grant requested for server '{server_name}' but no refresh token is available"
            )))?;
            params.push(("grant_type".into(), "refresh_token".into()));
            params.push(("refresh_token".into(), refresh_token));
        }
        crate::app::auth::OAuthGrantType::Auto => unreachable!("auto is resolved earlier"),
        crate::app::auth::OAuthGrantType::DeviceCode | crate::app::auth::OAuthGrantType::AuthorizationCode => {
            unreachable!("interactive grants are resolved earlier")
        }
    }

    if !config.scopes.is_empty() {
        params.push(("scope".into(), config.scopes.join(" ")));
    }
    if let Some(audience) = &config.audience {
        params.push(("audience".into(), audience.clone()));
    }
    if let Some(resource) = &config.resource {
        params.push(("resource".into(), resource.clone()));
    }

    let mut request = client.post(&config.token_url);
    match config.auth_method {
        crate::app::auth::OAuthClientAuthMethod::ClientSecretPost => {
            if let Some(client_id) = &config.client_id {
                params.push(("client_id".into(), client_id.clone()));
            }
            if let Some(client_secret) = &config.client_secret {
                params.push(("client_secret".into(), client_secret.clone()));
            }
        }
        crate::app::auth::OAuthClientAuthMethod::ClientSecretBasic => {
            request = request.basic_auth(
                config.client_id.clone().unwrap_or_default(),
                config.client_secret.clone(),
            );
        }
        crate::app::auth::OAuthClientAuthMethod::None => {
            if let Some(client_id) = &config.client_id {
                params.push(("client_id".into(), client_id.clone()));
            }
        }
    }

    let response = request
        .form(&params)
        .send()
        .await
        .map_err(|e| McpError::ExecutionFailed(format!("OAuth token request failed for server '{server_name}': {e}")))?;
    let status = response.status();
    if !status.is_success() {
        return Err(McpError::ExecutionFailed(format!(
            "OAuth token endpoint returned status {status} for server '{server_name}'"
        )));
    }

    let token: OAuthTokenResponse =
        response
            .json()
            .await
            .map_err(|e| McpError::ExecutionFailed(format!(
                "OAuth token endpoint returned invalid JSON for server '{server_name}': {e}"
            )))?;
    if token.access_token.trim().is_empty() {
        return Err(McpError::ExecutionFailed(format!(
            "OAuth token endpoint returned an empty access token for server '{server_name}'"
        )));
    }

    let stored = StoredMcpToken {
        access_token: token.access_token,
        token_type: token.token_type.or(Some("Bearer".into())),
        refresh_token: token
            .refresh_token
            .or_else(|| cached_token.and_then(|token| token.refresh_token.clone()))
            .or_else(|| config.refresh_token.clone()),
        expires_at_epoch_secs: token
            .expires_in
            .as_ref()
            .and_then(parse_expires_in_secs)
            .map(|secs| current_epoch_secs() + secs),
    };

    write_mcp_token_record(server_name, &stored).map_err(|e| McpError::ExecutionFailed(format!("Failed to persist OAuth token for server '{server_name}': {e}")))?;

    Ok(stored)
}

enum McpConnectionKind {
    Stdio(Box<McpConnection>),
    Http(Box<HttpMcpConnection>),
}

impl McpConnectionKind {
    async fn rpc_call(
        &mut self,
        method: &str,
        params: serde_json::Value,
    ) -> Result<serde_json::Value, McpError> {
        match self {
            McpConnectionKind::Stdio(c) => c.rpc_call(method, params).await,
            McpConnectionKind::Http(c) => c.rpc_call(method, params).await,
        }
    }
}

struct McpConnection {
    _child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl McpConnection {
    async fn spawn(
        command: &str,
        args: &[String],
        cwd: Option<&std::path::Path>,
        envs: &HashMap<String, String>,
    ) -> Result<Self, McpError> {
        let mut cmd = tokio::process::Command::new(command);
        cmd.args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null());
        if let Some(cwd) = cwd {
            cmd.current_dir(cwd);
        }
        if !envs.is_empty() {
            cmd.envs(envs);
        }
        let mut child = cmd.spawn().map_err(|e| McpError::ConnectionFailed(format!("Failed to spawn MCP server '{command}': {e}")))?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| McpError::ConnectionFailed("Failed to capture MCP server stdin".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| McpError::ConnectionFailed("Failed to capture MCP server stdout".into()))?;

        let mut conn = Self {
            _child: child,
            stdin,
            stdout: BufReader::new(stdout),
        };

        let init_req = json!({
            "jsonrpc": "2.0",
            "id": next_request_id(),
            "method": RPC_METHOD_INITIALIZE,
            "params": {
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": {
                    "name": "lingshu",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        });

        conn.send_request(&init_req).await?;
        conn.read_response().await?;

        let notif = json!({
            "jsonrpc": "2.0",
            "method": RPC_NOTIFICATION_INITIALIZED
        });
        conn.send_request(&notif).await?;

        Ok(conn)
    }

    async fn send_request(&mut self, request: &serde_json::Value) -> Result<(), McpError> {
        let msg = serde_json::to_string(request).map_err(|e| McpError::ExecutionFailed(format!("JSON serialization error: {e}")))?;

        self.stdin
            .write_all(msg.as_bytes())
            .await
            .map_err(|e| McpError::ConnectionFailed(format!("Failed to write to MCP server stdin: {e}")))?;

        self.stdin
            .write_all(b"\n")
            .await
            .map_err(|e| McpError::ConnectionFailed(format!("Failed to write newline to MCP server stdin: {e}")))?;

        self.stdin
            .flush()
            .await
            .map_err(|e| McpError::ConnectionFailed(format!("Failed to flush MCP server stdin: {e}")))?;

        Ok(())
    }

    async fn read_response(&mut self) -> Result<serde_json::Value, McpError> {
        let mut line = String::new();
        self.stdout
            .read_line(&mut line)
            .await
            .map_err(|e| McpError::ConnectionFailed(format!("Failed to read from MCP server stdout: {e}")))?;

        if line.is_empty() {
            return Err(McpError::ConnectionFailed("MCP server closed connection (empty response)".into()));
        }

        serde_json::from_str(&line).map_err(|e| McpError::ExecutionFailed(format!("Invalid JSON from MCP server: {e} — raw: {line}")))
    }

    async fn rpc_call(
        &mut self,
        method: &str,
        params: serde_json::Value,
    ) -> Result<serde_json::Value, McpError> {
        let id = next_request_id();
        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        });

        self.send_request(&request).await?;
        let response = self.read_response().await?;

        if let Some(err) = response.get("error") {
            let msg = err
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("unknown MCP error");
            return Err(McpError::RpcError(msg.to_string()));
        }

        Ok(response.get("result").cloned().unwrap_or(json!(null)))
    }
}

pub struct McpServerConfig {
    pub url: Option<String>,
    pub bearer_token: Option<String>,
    pub oauth: Option<OAuthConfig>,
    pub headers: HashMap<String, String>,
    pub command: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub envs: HashMap<String, String>,
    pub timeout: Option<u64>,
    pub connect_timeout: Option<u64>,
}

use dashmap::DashMap;
use std::sync::OnceLock;

static MCP_CONNECTIONS: OnceLock<DashMap<String, Mutex<McpConnectionKind>>> = OnceLock::new();

fn connections() -> &'static DashMap<String, Mutex<McpConnectionKind>> {
    MCP_CONNECTIONS.get_or_init(DashMap::new)
}

pub async fn get_or_connect(server_name: &str, cfg: McpServerConfig) -> Result<(), McpError> {
    let pool = connections();
    if pool.contains_key(server_name) {
        return Ok(());
    }

    let timeout_secs = cfg.timeout.unwrap_or(30);
    let connect_timeout_secs = cfg.connect_timeout.unwrap_or(10);

    let kind = if let Some(ref url) = cfg.url {
        let auth = if let Some(oauth) = cfg.oauth.clone() {
            HttpAuthState::OAuth {
                config: Box::new(oauth),
                token: read_mcp_token_record(server_name),
            }
        } else if cfg.bearer_token.is_some() || read_mcp_token(server_name).is_some() {
            HttpAuthState::StaticBearer(
                cfg.bearer_token
                    .clone()
                    .or_else(|| read_mcp_token(server_name)),
            )
        } else {
            HttpAuthState::None
        };
        let http = HttpMcpConnection::connect(
            server_name,
            url,
            auth,
            cfg.headers,
            timeout_secs,
            connect_timeout_secs,
        )
        .await?;
        McpConnectionKind::Http(Box::new(http))
    } else {
        let conn =
            McpConnection::spawn(&cfg.command, &cfg.args, cfg.cwd.as_deref(), &cfg.envs).await?;
        McpConnectionKind::Stdio(Box::new(conn))
    };

    pool.insert(server_name.to_string(), Mutex::new(kind));
    Ok(())
}

pub fn reload_mcp_connections() {
    connections().clear();
}

pub async fn rpc_call(server_name: &str, method: &str, params: serde_json::Value) -> Result<serde_json::Value, McpError> {
    let pool = connections();
    let conn_mutex = pool
        .get(server_name)
        .ok_or_else(|| McpError::ConnectionFailed(format!("Connection to '{}' not found", server_name)))?;
    let mut conn = conn_mutex.value().lock().await;
    conn.rpc_call(method, params).await
}