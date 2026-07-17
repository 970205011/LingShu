use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::path::PathBuf;

use lingshu_tools::config_ref::resolve_lingshu_home;
use lingshu_types::ToolError;

use crate::app::auth::read_mcp_token;
use crate::ids::config::{ConfiguredMcpServer, OAuthConfig, OAuthGrantType, OAuthClientAuthMethod, McpServerConfig};
use crate::ids::host::McpProbeResult;
use crate::app::client::get_or_connect;

fn mcp_config_path() -> Option<PathBuf> {
    Some(resolve_lingshu_home().join("mcp.json"))
}

fn yaml_config_path() -> Option<PathBuf> {
    Some(resolve_lingshu_home().join("config.yaml"))
}

fn expand_config_string(value: &str) -> String {
    shellexpand::env(value)
        .map(|expanded| expanded.into_owned())
        .unwrap_or_else(|_| value.to_string())
}

pub(crate) fn parse_expanded_string(value: Option<&serde_json::Value>) -> Option<String> {
    value.and_then(|v| v.as_str()).map(expand_config_string)
}

pub(crate) fn parse_expanded_path(value: Option<&serde_json::Value>) -> Option<PathBuf> {
    parse_expanded_string(value).map(PathBuf::from)
}

pub(crate) fn parse_string_array(value: Option<&serde_json::Value>) -> Vec<String> {
    value
        .and_then(|a| a.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(expand_config_string))
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn parse_string_map(value: Option<&serde_json::Value>) -> HashMap<String, String> {
    value
        .and_then(|obj| obj.as_object())
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), expand_config_string(s))))
                .collect()
        })
        .unwrap_or_default()
}

fn parse_oauth_grant_type(value: Option<&str>) -> OAuthGrantType {
    match value.unwrap_or("auto").trim().to_ascii_lowercase().as_str() {
        "client_credentials" | "client-credentials" => OAuthGrantType::ClientCredentials,
        "refresh_token" | "refresh-token" => OAuthGrantType::RefreshToken,
        "device_code" | "device-code" => OAuthGrantType::DeviceCode,
        "authorization_code" | "authorization-code" => OAuthGrantType::AuthorizationCode,
        _ => OAuthGrantType::Auto,
    }
}

fn parse_oauth_auth_method(value: Option<&str>) -> OAuthClientAuthMethod {
    match value
        .unwrap_or("client_secret_post")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "client_secret_basic" | "client-secret-basic" => OAuthClientAuthMethod::ClientSecretBasic,
        "none" => OAuthClientAuthMethod::None,
        _ => OAuthClientAuthMethod::ClientSecretPost,
    }
}

pub(crate) fn parse_oauth_config(value: Option<&serde_json::Value>) -> Option<OAuthConfig> {
    let oauth = value?.as_object()?;
    let token_url = oauth
        .get("token_url")
        .and_then(|value| value.as_str())
        .map(expand_config_string)
        .filter(|value| !value.trim().is_empty())?;

    Some(OAuthConfig {
        token_url,
        grant_type: parse_oauth_grant_type(
            oauth.get("grant_type").and_then(|value| value.as_str()),
        ),
        client_id: oauth
            .get("client_id")
            .and_then(|value| value.as_str())
            .map(expand_config_string),
        client_secret: oauth
            .get("client_secret")
            .and_then(|value| value.as_str())
            .map(expand_config_string),
        auth_method: parse_oauth_auth_method(
            oauth.get("auth_method").and_then(|value| value.as_str()),
        ),
        device_authorization_url: oauth
            .get("device_authorization_url")
            .and_then(|value| value.as_str())
            .map(expand_config_string),
        authorization_url: oauth
            .get("authorization_url")
            .and_then(|value| value.as_str())
            .map(expand_config_string),
        redirect_url: oauth
            .get("redirect_url")
            .and_then(|value| value.as_str())
            .map(expand_config_string),
        use_pkce: oauth.get("use_pkce").and_then(|value| value.as_bool()),
        scopes: oauth
            .get("scopes")
            .and_then(|value| value.as_array())
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_str().map(expand_config_string))
                    .collect()
            })
            .unwrap_or_default(),
        audience: oauth
            .get("audience")
            .and_then(|value| value.as_str())
            .map(expand_config_string),
        resource: oauth
            .get("resource")
            .and_then(|value| value.as_str())
            .map(expand_config_string),
        refresh_token: oauth
            .get("refresh_token")
            .and_then(|value| value.as_str())
            .map(expand_config_string),
        authorization_params: oauth
            .get("authorization_params")
            .and_then(|value| value.as_object())
            .map(|values| {
                values
                    .iter()
                    .filter_map(|(key, value)| {
                        value
                            .as_str()
                            .map(|value| (key.clone(), expand_config_string(value)))
                    })
                    .collect()
            })
            .unwrap_or_default(),
        extra_params: oauth
            .get("extra_params")
            .and_then(|value| value.as_object())
            .map(|values| {
                values
                    .iter()
                    .filter_map(|(key, value)| {
                        value
                            .as_str()
                            .map(|value| (key.clone(), expand_config_string(value)))
                    })
                    .collect()
            })
            .unwrap_or_default(),
    })
}

fn parse_configured_server(name: &str, server_config: &serde_json::Value) -> ConfiguredMcpServer {
    let token_from_store = read_mcp_token(name).is_some();
    ConfiguredMcpServer {
        name: name.to_string(),
        enabled: server_config
            .get("enabled")
            .and_then(|value| value.as_bool())
            .unwrap_or(true),
        url: parse_expanded_string(server_config.get("url")),
        bearer_token: parse_expanded_string(server_config.get("bearer_token")),
        oauth: parse_oauth_config(server_config.get("oauth")),
        command: parse_expanded_string(server_config.get("command")).unwrap_or_default(),
        args: parse_string_array(server_config.get("args")),
        cwd: parse_expanded_path(server_config.get("cwd")),
        env: parse_string_map(server_config.get("env")),
        headers: parse_string_map(server_config.get("headers")),
        timeout: server_config.get("timeout").and_then(|t| t.as_u64()),
        connect_timeout: server_config
            .get("connect_timeout")
            .and_then(|t| t.as_u64()),
        include: parse_string_array(server_config.get("tools").and_then(|t| t.get("include"))),
        exclude: parse_string_array(server_config.get("tools").and_then(|t| t.get("exclude"))),
        token_from_config: server_config
            .get("bearer_token")
            .and_then(|t| t.as_str())
            .is_some(),
        token_from_store,
    }
}

pub fn to_runtime_server_config(server: &ConfiguredMcpServer) -> McpServerConfig {
    McpServerConfig {
        url: server.url.clone(),
        bearer_token: server.bearer_token.clone(),
        oauth: server.oauth.clone(),
        headers: server.headers.clone(),
        command: server.command.clone(),
        args: server.args.clone(),
        cwd: server.cwd.clone(),
        envs: server.env.clone(),
        timeout: server.timeout,
        connect_timeout: server.connect_timeout,
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct YamlConfigFile {
    mcp_servers: HashMap<String, YamlMcpServer>,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
struct YamlMcpToolsFilter {
    include: Vec<String>,
    exclude: Vec<String>,
    resources: bool,
    prompts: bool,
}

impl Default for YamlMcpToolsFilter {
    fn default() -> Self {
        Self {
            include: Vec::new(),
            exclude: Vec::new(),
            resources: true,
            prompts: true,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default)]
struct YamlMcpServer {
    url: Option<String>,
    bearer_token: Option<String>,
    oauth: Option<YamlMcpOauth>,
    headers: HashMap<String, String>,
    command: String,
    args: Vec<String>,
    env: HashMap<String, String>,
    cwd: Option<PathBuf>,
    enabled: bool,
    timeout: Option<u64>,
    connect_timeout: Option<u64>,
    tools: YamlMcpToolsFilter,
}

#[derive(Debug, Deserialize, Serialize, Default)]
#[serde(default)]
struct YamlMcpOauth {
    token_url: String,
    grant_type: Option<String>,
    client_id: Option<String>,
    client_secret: Option<String>,
    auth_method: Option<String>,
    device_authorization_url: Option<String>,
    authorization_url: Option<String>,
    redirect_url: Option<String>,
    use_pkce: Option<bool>,
    scopes: Vec<String>,
    audience: Option<String>,
    resource: Option<String>,
    refresh_token: Option<String>,
    authorization_params: HashMap<String, String>,
    extra_params: HashMap<String, String>,
}

impl Default for YamlMcpServer {
    fn default() -> Self {
        Self {
            url: None,
            bearer_token: None,
            oauth: None,
            headers: HashMap::new(),
            command: String::new(),
            args: Vec::new(),
            env: HashMap::new(),
            cwd: None,
            enabled: true,
            timeout: None,
            connect_timeout: None,
            tools: YamlMcpToolsFilter::default(),
        }
    }
}

pub(crate) fn apply_tool_filter(
    tools: &[serde_json::Value],
    include: &[String],
    exclude: &[String],
) -> Vec<serde_json::Value> {
    tools
        .iter()
        .filter(|t| {
            let name = t.get("name").and_then(|n| n.as_str()).unwrap_or("");
            if !include.is_empty() {
                include.iter().any(|i| i == name)
            } else if !exclude.is_empty() {
                !exclude.iter().any(|e| e == name)
            } else {
                true
            }
        })
        .cloned()
        .collect()
}

pub fn extract_tool_filter(server_config: &serde_json::Value) -> (Vec<String>, Vec<String>) {
    let tools_cfg = server_config.get("tools");
    let include: Vec<String> = tools_cfg
        .and_then(|t| t.get("include"))
        .and_then(|a| a.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let exclude: Vec<String> = tools_cfg
        .and_then(|t| t.get("exclude"))
        .and_then(|a| a.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    (include, exclude)
}

pub fn load_mcp_config(include_disabled: bool) -> Result<serde_json::Value, ToolError> {
    if let Some(path) = yaml_config_path()
        && path.is_file()
    {
        let content = std::fs::read_to_string(&path).map_err(|e| ToolError::ExecutionFailed {
            tool: "mcp_client".into(),
            message: format!("Failed to read config.yaml: {e}"),
        })?;
        let config: YamlConfigFile =
            serde_yml::from_str(&content).map_err(|e| ToolError::ExecutionFailed {
                tool: "mcp_client".into(),
                message: format!("Invalid config.yaml: {e}"),
            })?;

        if !config.mcp_servers.is_empty() {
            let mut servers = serde_json::Map::new();
            for (name, server) in config.mcp_servers {
                if !include_disabled && !server.enabled {
                    continue;
                }
                if server.url.is_none() && server.command.trim().is_empty() {
                    continue;
                }
                servers.insert(
                    name,
                    json!({
                        "command": server.command,
                        "args": server.args,
                        "env": server.env,
                        "cwd": server.cwd,
                        "enabled": server.enabled,
                        "url": server.url,
                        "bearer_token": server.bearer_token,
                        "oauth": server.oauth,
                        "headers": server.headers,
                        "timeout": server.timeout,
                        "connect_timeout": server.connect_timeout,
                        "tools": {
                            "include": server.tools.include,
                            "exclude": server.tools.exclude,
                            "resources": server.tools.resources,
                            "prompts": server.tools.prompts,
                        },
                    }),
                );
            }
            return Ok(json!({ "mcpServers": servers }));
        }
    }

    if let Some(path) = mcp_config_path().filter(|path| path.is_file()) {
        let content = std::fs::read_to_string(&path).map_err(|e| ToolError::ExecutionFailed {
            tool: "mcp_client".into(),
            message: format!("Failed to read MCP config: {e}"),
        })?;

        return serde_json::from_str(&content).map_err(|e| ToolError::ExecutionFailed {
            tool: "mcp_client".into(),
            message: format!("Invalid MCP config JSON: {e}"),
        });
    }

    Ok(json!({ "mcpServers": {} }))
}

fn configured_servers_internal(
    include_disabled: bool,
) -> Result<Vec<ConfiguredMcpServer>, ToolError> {
    let config = load_mcp_config(include_disabled)?;
    let servers = config
        .get("mcpServers")
        .and_then(|s| s.as_object())
        .ok_or_else(|| ToolError::ExecutionFailed {
            tool: "mcp_client".into(),
            message: "MCP config missing 'mcpServers' object".into(),
        })?;

    let mut parsed: Vec<ConfiguredMcpServer> = servers
        .iter()
        .map(|(name, value)| parse_configured_server(name, value))
        .collect();
    parsed.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(parsed)
}

pub fn configured_servers() -> Result<Vec<ConfiguredMcpServer>, ToolError> {
    configured_servers_internal(false)
}

pub fn configured_servers_with_disabled() -> Result<Vec<ConfiguredMcpServer>, ToolError> {
    configured_servers_internal(true)
}

pub async fn probe_configured_server(server_name: &str) -> Result<McpProbeResult, ToolError> {
    let server = configured_servers_with_disabled()?
        .into_iter()
        .find(|server| server.name == server_name)
        .ok_or_else(|| ToolError::InvalidArgs {
            tool: "mcp_client".into(),
            message: format!("Unknown MCP server '{server_name}'"),
        })?;

    if !server.enabled {
        return Err(ToolError::InvalidArgs {
            tool: "mcp_client".into(),
            message: format!("MCP server '{server_name}' is disabled. Enable it before testing."),
        });
    }

    get_or_connect(server_name, to_runtime_server_config(&server)).await?;

    let pool = crate::app::client::connections();
    let conn_mutex = pool
        .get(server_name)
        .ok_or_else(|| ToolError::ExecutionFailed {
            tool: "mcp_client".into(),
            message: format!("Connection to '{server_name}' not found after connect"),
        })?;

    let mut conn = conn_mutex.value().lock().await;
    let result = conn.rpc_call("tools/list", json!({})).await?;
    let tools: Vec<(String, String)> = result
        .get("tools")
        .and_then(|t| t.as_array())
        .map(|tools| {
            let filtered = apply_tool_filter(tools, &server.include, &server.exclude);
            filtered
                .iter()
                .map(|tool| {
                    (
                        tool.get("name")
                            .and_then(|n| n.as_str())
                            .unwrap_or("unknown")
                            .to_string(),
                        tool.get("description")
                            .and_then(|d| d.as_str())
                            .unwrap_or("")
                            .to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(McpProbeResult {
        server_name: server.name,
        transport: if server.url.is_some() {
            "http".into()
        } else {
            "stdio".into()
        },
        tool_count: tools.len(),
        tools,
    })
}