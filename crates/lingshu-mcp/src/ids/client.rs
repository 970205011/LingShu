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
    #[error("Invalid arguments: {0}")]
    InvalidArgs(String),
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
    #[error("Timed out")]
    Timeout,
    #[error("Cancelled")]
    Cancelled,
    #[error("Unknown: {0}")]
    Unknown(String),
}