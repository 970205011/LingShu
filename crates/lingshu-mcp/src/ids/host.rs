use async_trait::async_trait;

use crate::ids::client::McpError;

#[async_trait]
pub trait McpHost: Send + Sync {
    async fn connect_server(&self, server_name: &str) -> Result<(), McpError>;
    async fn get_client(&self, server_name: &str) -> Result<Box<dyn super::client::McpClient>, McpError>;
    async fn register_dynamic_tools(&self);
    fn reload_connections(&self);
}

#[derive(Debug, Clone)]
pub struct McpServerStatus {
    pub name: String,
    pub connected: bool,
    pub transport: String,
    pub tool_count: usize,
}

#[derive(Debug, Clone)]
pub struct McpProbeResult {
    pub server_name: String,
    pub transport: String,
    pub tool_count: usize,
    pub tools: Vec<(String, String)>,
}