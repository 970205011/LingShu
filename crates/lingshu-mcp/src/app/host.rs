use async_trait::async_trait;
use lingshu_tools::registry::ToolRegistry;
use serde_json::json;

use crate::ids::client::McpClient;
use crate::ids::host::{McpHost, McpServerStatus};
use crate::ids::client::McpError;
use crate::app::client::{get_or_connect, rpc_call, reload_mcp_connections};
use crate::app::config::{configured_servers, ConfiguredMcpServer};
use crate::app::auth::parse_oauth_config;

pub struct McpHostImpl;

#[async_trait]
impl McpHost for McpHostImpl {
    async fn connect(&self, server_name: &str) -> Result<(), McpError> {
        let servers = configured_servers()?;
        let server = servers.into_iter()
            .find(|s| s.name == server_name)
            .ok_or_else(|| McpError::ConnectionFailed(format!("Unknown MCP server '{server_name}'")))?;
        
        let runtime_config = to_runtime_config(&server);
        get_or_connect(server_name, runtime_config).await
    }

    async fn get_client(&self, server_name: &str) -> Result<Box<dyn McpClient>, McpError> {
        self.connect(server_name).await?;
        Ok(Box::new(McpClientImpl { server_name: server_name.to_string() }))
    }

    async fn discover_and_register(&self, registry: &mut ToolRegistry) -> Result<(), McpError> {
        crate::app::registry::discover_and_register_mcp_tools(registry).await;
        Ok(())
    }

    fn reload_connections(&self) {
        reload_mcp_connections();
    }

    fn list_servers(&self) -> Vec<McpServerStatus> {
        let servers = match configured_servers() {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        
        servers.into_iter().map(|s| {
            let transport = if s.url.is_some() { "http".to_string() } else { "stdio".to_string() };
            McpServerStatus {
                name: s.name,
                connected: false,
                transport,
                tool_count: 0,
            }
        }).collect()
    }
}

struct McpClientImpl {
    server_name: String,
}

#[async_trait]
impl McpClient for McpClientImpl {
    async fn list_tools(&self) -> Result<Vec<lingshu_types::ToolSchema>, McpError> {
        let result = rpc_call(&self.server_name, "tools/list", json!({})).await?;
        let tools = result.get("tools").and_then(|t| t.as_array());
        let tools = tools.map_or(&[] as &[_], |v| v);
        
        tools.iter().map(|t| {
            Ok(lingshu_types::ToolSchema {
                name: t.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string(),
                description: t.get("description").and_then(|d| d.as_str()).unwrap_or("").to_string(),
                parameters: t.get("inputSchema").cloned().unwrap_or(json!({})),
                strict: None,
            })
        }).collect()
    }

    async fn call_tool(&self, name: &str, args: serde_json::Value) -> Result<String, McpError> {
        let result = rpc_call(&self.server_name, "tools/call", json!({
            "name": name,
            "arguments": args
        })).await?;
        
        if let Some(content) = result.get("content").and_then(|c| c.as_array()) {
            let texts: Vec<&str> = content
                .iter()
                .filter_map(|item| {
                    if item.get("type").and_then(|t| t.as_str()) == Some("text") {
                        item.get("text").and_then(|t| t.as_str())
                    } else {
                        None
                    }
                })
                .collect();
            if !texts.is_empty() {
                return Ok(texts.join("\n"));
            }
        }
        
        Ok(serde_json::to_string_pretty(&result).unwrap_or_else(|_| result.to_string()))
    }

    async fn list_resources(&self) -> Result<serde_json::Value, McpError> {
        rpc_call(&self.server_name, "resources/list", json!({})).await
    }

    async fn read_resource(&self, uri: &str) -> Result<String, McpError> {
        let result = rpc_call(&self.server_name, "resources/read", json!({
            "uri": uri
        })).await?;
        Ok(result.to_string())
    }

    fn server_name(&self) -> &str {
        &self.server_name
    }
}

pub fn to_runtime_config(server: &ConfiguredMcpServer) -> crate::app::client::McpServerConfig {
    crate::app::client::McpServerConfig {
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