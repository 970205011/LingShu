use lingshu_tools::registry::ToolRegistry;

use crate::ids::host::McpHost;
use crate::ids::client::McpError;

pub fn register_dynamic_tools(
    host: &dyn McpHost,
    registry: &mut ToolRegistry,
) -> Result<(), McpError> {
    Ok(())
}