use lingshu_tools::registry::ToolRegistry;

use crate::ids::host::McpHost;

pub fn discover_and_register_mcp_tools(host: &dyn McpHost, registry: &mut ToolRegistry) {
    host.register_dynamic_tools();
}