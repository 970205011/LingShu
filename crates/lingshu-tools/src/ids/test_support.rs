//! # Test Support IDS
//!
//! Testing utilities exposed for integration tests.
//!
//! This module defines the **test contract** for web search and extract testing.
//! Implementation details live in `tools/web/`.

pub use crate::tools::web::WebExtractTool;
pub use crate::tools::web::search::backend::SearchResult;
pub use crate::tools::web::search::backends::mock::{MockBackend, MockExtractMode, MockMode};
pub use crate::tools::web::search::content_extract::RawExtractPage;
pub use crate::tools::web::search::registry::{
    register_web_search_backend, reset_registry_for_tests, test_registry_lock,
};
pub use crate::tools::web::search::{
    get_web_search_backend, load_web_search_config_from_path, load_web_tools_config_from_path,
    list_web_provider_setup_schemas,
};
pub use crate::tools::web::search::backends::ddgs::{
    DdgsEngine, DdgsSelectionMode, DdgsSettings, ImpersonateOs, metasearch_text,
    bing_page_reports_no_results, engine_reports_no_results, extend_pool, is_bot_challenge,
    is_engine_blocked, normalize_bing_url, normalize_ddg_url, parse_bing_html, parse_ddg_html,
    parse_ddg_lite, parse_engine_html, pick_random_profile, rank_and_select, resolve_profile,
    resolve_profile_with, select_ranked, select_raw,
};
pub use crate::tools::web::search::config::SearchOptions;
pub use crate::tools::web::search::provider_capabilities::{supports_crawl, supports_extract, supports_search};
pub use crate::tools::backends::{BackendKind, ExecOutput, ModalTransportMode};
pub use crate::tools::terminal::{cleanup_backend_for_task};

use crate::registry::{ToolContext, ToolHandler};
use crate::tools::process::{GetProcessOutputTool, KillProcessTool, RunProcessTool, WaitForProcessTool};
use crate::tools::terminal::TerminalTool;
use lingshu_types::ToolError;
use serde_json::Value;

pub async fn terminal_execute(args: Value, ctx: &ToolContext) -> Result<String, ToolError> {
    TerminalTool.execute(args, ctx).await
}

pub async fn run_process_execute(args: Value, ctx: &ToolContext) -> Result<String, ToolError> {
    RunProcessTool.execute(args, ctx).await
}

pub async fn kill_process_execute(args: Value, ctx: &ToolContext) -> Result<String, ToolError> {
    KillProcessTool.execute(args, ctx).await
}

pub async fn get_process_output_execute(args: Value, ctx: &ToolContext) -> Result<String, ToolError> {
    GetProcessOutputTool.execute(args, ctx).await
}

pub async fn wait_for_process_execute(args: Value, ctx: &ToolContext) -> Result<String, ToolError> {
    WaitForProcessTool.execute(args, ctx).await
}
