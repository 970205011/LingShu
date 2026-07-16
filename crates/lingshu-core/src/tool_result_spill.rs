//! Re-export spill-to-artifact from lingshu-tools (single implementation).

pub use lingshu_tools::artifact_spill::{
    SpillConfig, SpillOutcome, SpillSequence, SpillWritten, WEB_EXTRACT_INLINE_BYTES,
    WEB_SEARCH_INLINE_BYTES, apply_web_extract_content_spill, enforce_turn_budget, maybe_spill,
    web_extract_inline_threshold, web_search_inline_threshold, web_search_spilled_json,
    write_artifact_proactive,
};
