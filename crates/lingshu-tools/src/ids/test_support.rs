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
    DdgsEngine, bing_page_reports_no_results, engine_reports_no_results, is_bot_challenge,
    is_engine_blocked, normalize_bing_url, normalize_ddg_url, parse_bing_html, parse_ddg_html,
    parse_ddg_lite, parse_engine_html, pick_random_profile, rank_and_select, resolve_profile,
    resolve_profile_with, select_ranked,
};
pub use crate::tools::web::search::provider_capabilities::{supports_crawl, supports_extract, supports_search};
pub use crate::tools::backends::{BackendKind, ExecOutput, ModalTransportMode};
pub use crate::tools::process::{GetProcessOutputTool, KillProcessTool, RunProcessTool, WaitForProcessTool};
pub use crate::tools::terminal::{TerminalTool, cleanup_backend_for_task};