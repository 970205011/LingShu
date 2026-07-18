use async_trait::async_trait;

use crate::ids::client::{McpClient, McpError};
use crate::ids::host::McpHost;
use crate::app::client::{get_or_connect, reload_mcp_connections, rpc_call};
use crate::app::config::{configured_servers, to_runtime_server_config};
use crate::app::registry::discover_and_register_mcp_tools;

#[allow(dead_code)]
pub struct McpHostImpl;

#[async_trait]
impl McpHost for McpHostImpl {
    async fn connect_server(&self, server_name: &str) -> Result<(), McpError> {
        let servers = configured_servers().map_err(|e| McpError::ConnectionFailed(e.to_string()))?;
        let server = servers
            .into_iter()
            .find(|s| s.name == server_name)
            .ok_or_else(|| McpError::ConnectionFailed(format!("Unknown MCP server '{server_name}'")))?;
        get_or_connect(server_name, to_runtime_server_config(&server))
            .await
            .map_err(|e| McpError::ConnectionFailed(e.to_string()))
    }

    async fn get_client(&self, server_name: &str) -> Result<Box<dyn McpClient>, McpError> {
        self.connect_server(server_name).await?;
        Ok(Box::new(McpClientImpl {
            server_name: server_name.to_string(),
        }))
    }

    async fn register_dynamic_tools(&self) {
        let mut registry = lingshu_tools::ToolRegistry::new();
        discover_and_register_mcp_tools(&mut registry).await;
    }

    fn reload_connections(&self) {
        reload_mcp_connections();
    }
}

#[allow(dead_code)]
struct McpClientImpl {
    server_name: String,
}

#[async_trait]
impl McpClient for McpClientImpl {
    async fn list_tools(&self) -> Result<Vec<lingshu_types::ToolSchema>, McpError> {
        let result = rpc_call(&self.server_name, "tools/list", serde_json::json!({}))
            .await
            .map_err(|e| McpError::RpcError(e.to_string()))?;
        let tools: Vec<lingshu_types::ToolSchema> = result
            .get("tools")
            .and_then(|t| t.as_array())
            .map(|tools| {
                tools
                    .iter()
                    .filter_map(|t| serde_json::from_value(t.clone()).ok())
                    .collect()
            })
            .unwrap_or_default();
        Ok(tools)
    }

    async fn call_tool(&self, name: &str, args: serde_json::Value) -> Result<String, McpError> {
        let result = rpc_call(
            &self.server_name,
            "tools/call",
            serde_json::json!({ "name": name, "arguments": args }),
        )
        .await
        .map_err(|e| McpError::RpcError(e.to_string()))?;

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
        rpc_call(&self.server_name, "resources/list", serde_json::json!({}))
            .await
            .map_err(|e| McpError::RpcError(e.to_string()))
    }

    async fn read_resource(&self, uri: &str) -> Result<String, McpError> {
        let result = rpc_call(
            &self.server_name,
            "resources/read",
            serde_json::json!({ "uri": uri }),
        )
        .await
        .map_err(|e| McpError::RpcError(e.to_string()))?;

        if let Some(content) = result.get("content").and_then(|c| c.as_str()) {
            Ok(content.to_string())
        } else {
            Ok(serde_json::to_string_pretty(&result).unwrap_or_else(|_| result.to_string()))
        }
    }

    fn server_name(&self) -> &str {
        &self.server_name
    }
}