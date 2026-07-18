pub use crate::app::client::reload_mcp_connections;

use async_trait::async_trait;
use serde_json::Value;

use lingshu_types::ToolSchema;

#[async_trait]
pub trait McpClient: Send + Sync {
    async fn list_tools(&self) -> Result<Vec<ToolSchema>, McpError>;
    async fn call_tool(&self, name: &str, args: Value) -> Result<String, McpError>;
    async fn list_resources(&self) -> Result<Value, McpError>;
    async fn read_resource(&self, uri: &str) -> Result<String, McpError>;
    fn server_name(&self) -> &str;
}

#[derive(thiserror::Error, Debug)]
pub enum McpError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("RPC error: {0}")]
    RpcError(String),
    #[error("Tool not found: {0}")]
    ToolNotFound(String),
    #[error("Invalid response: {0}")]
    InvalidResponse(String),
    #[error("Authentication failed: {0}")]
    AuthFailed(String),
    #[error("Other: {0}")]
    Other(String),
}

impl From<lingshu_types::ToolError> for McpError {
    fn from(e: lingshu_types::ToolError) -> Self {
        match e {
            lingshu_types::ToolError::ExecutionFailed { tool, message } => {
                McpError::RpcError(format!("{}: {}", tool, message))
            }
            lingshu_types::ToolError::InvalidArgs { tool, message } => {
                McpError::Other(format!("{}: {}", tool, message))
            }
            lingshu_types::ToolError::Other(message) => McpError::Other(message),
            lingshu_types::ToolError::NotFound(name) => McpError::ToolNotFound(name),
            lingshu_types::ToolError::Unavailable { tool, reason } => {
                McpError::ConnectionFailed(format!("{}: {}", tool, reason))
            }
            lingshu_types::ToolError::Timeout { tool, seconds } => {
                McpError::RpcError(format!("{}: timeout after {}s", tool, seconds))
            }
            lingshu_types::ToolError::PermissionDenied(message) => {
                McpError::AuthFailed(message)
            }
            lingshu_types::ToolError::CapabilityDenied { tool, .. } => {
                McpError::AuthFailed(format!("{} requires capability", tool))
            }
            _ => McpError::Other(e.to_string()),
        }
    }
}