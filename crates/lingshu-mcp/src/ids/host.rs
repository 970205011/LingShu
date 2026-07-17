use async_trait::async_trait;
use lingshu_tools::registry::ToolRegistry;

use crate::ids::client::{McpClient, McpError};

#[async_trait]
pub trait McpHost: Send + Sync {
    async fn connect(&self, server_name: &str) -> Result<(), McpError>;
    async fn get_client(&self, server_name: &str) -> Result<Box<dyn McpClient>, McpError>;
    async fn discover_and_register(&self, registry: &mut ToolRegistry) -> Result<(), McpError>;
    fn reload_connections(&self);
    fn list_servers(&self) -> Vec<McpServerStatus>;
}

pub struct McpServerStatus {
    pub name: String,
    pub connected: bool,
    pub transport: String,
    pub tool_count: usize,
}