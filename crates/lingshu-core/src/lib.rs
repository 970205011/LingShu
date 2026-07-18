#![allow(hidden_glob_reexports)]

pub mod ids;
pub use ids::*;

pub(crate) mod agent;
pub(crate) mod auxiliary_model;
pub(crate) mod completion_assessor;
pub(crate) mod compression;
pub(crate) mod config;
pub(crate) mod context_engine;
pub(crate) mod context_references;
pub(crate) mod conversation;

pub(crate) mod gateway_home;
pub(crate) mod goal_judge;
pub(crate) mod goals;
pub(crate) mod kanban;
pub(crate) mod local_provider_policy;
pub(crate) mod model_discovery;
pub(crate) mod model_router;
pub(crate) mod model_transfer;
pub(crate) mod multimodal_tool_content;
pub(crate) mod prompt_builder;
pub(crate) mod session_handoff;
pub(crate) mod shadow_judge;
pub(crate) mod state_snapshot;
pub(crate) mod steering;
pub(crate) mod sub_agent_runner;
pub(crate) mod subagent_registry;
pub(crate) mod tool_result_spill;

pub use agent::{
    Agent, AgentBuilder, AgentConfig, ApprovalChoice, ConversationResult, IsolatedAgentOptions,
    IterationBudget, SessionSnapshot, SessionState, StreamEvent,
};
pub use completion_assessor::{CompletionContext, CompletionPolicy, DefaultCompletionPolicy};
pub use compression::{
    CompressionParams, PRUNED_TOOL_PLACEHOLDER, SUMMARY_PREFIX, estimate_tokens,
};
pub use config::{
    AppConfig, AuxiliaryConfig, CliOverrides, ForwardAdapterKind, ForwardUpstreamConfig,
    GatewayConfig, GoalJudgeConfig, GoalsConfig, GroupPolicy, ImageGenerationConfig, McpServerConfig,
    MoaConfig, ProxyConfig, ShelfDetailsConfig, SmartRoutingYaml, ToolProgressMode,
    UnauthorizedDmBehavior, ensure_lingshu_home, gateway_image_cache_dir, gateway_media_dir,
    lingshu_home, personality_catalog, resolve_personality,
};
pub use context_engine::{
    BuiltinCompressorEngine, ContextEngine, ContextEngineSessionCtx, MAX_ENGINE_TOOLS,
    load_context_engine,
};
pub use context_references::{ContextRef, ExpansionResult, expand_context_refs};
pub use gateway_home::{
    HANDOFF_PLATFORM_HINT, handoff_platform_from_name, resolve_gateway_home_channel,
};
pub use goals::{
    GoalContinuationDecision, GoalState, GoalStatus, GoalStatusChip, GoalStore, InMemoryGoalStore,
    SqliteGoalStore, SubGoal, compact_status_chip, drain_goal_continuations_from_queue,
    evaluate_goal_after_turn, goal_flash_from_decision, goal_store_for_db,
    is_goal_continuation_text, looks_like_slash_command, next_continuation_prompt,
    prompt_queue_has_real_user_message, render_goal_block, render_subgoals_list, status_line,
};
pub use lingshu_llm::{
    CatalogData, ModelCatalog, ModelEntry, ModelTier, PricingPair, ProviderEntry, ResolvedModelSpec,
    ExpensiveModelWarning, INPUT_COST_WARNING_THRESHOLD, OUTPUT_COST_WARNING_THRESHOLD,
    expensive_model_warning, is_expensive_pricing,
};
pub use model_discovery::{
    DiscoveryAvailability, DiscoverySource, ProviderModels, discover_multiple,
    discover_provider_models, discovery_provider_statuses, live_discovery_availability,
    live_discovery_providers, merge_grouped_catalog_with_dynamic, normalize_discovery_provider,
};
pub use model_router::{
    SmartRoutingConfig, TurnRoute, classify_message, fallback_route, resolve_turn_route,
};
pub use model_transfer::{
    MODEL_TRANSFER_BUSY_MESSAGE, MODEL_TRANSFER_USAGE, ModelChangeOutcome, ModelSwitchOutcome,
    ModelTransferBrief, ModelTransferContext, ModelTransferError, ModelTransferOrchestrator,
    ModelTransferOutcome, ModelTransferTarget, context_window_for_model,
    create_model_transfer_provider, format_model_change_confirmation, format_model_change_error,
    format_model_change_result, format_model_switch_confirmation,
    format_model_transfer_confirmation, format_model_transfer_insights_section,
    format_model_transfer_result, format_model_transfer_user_message,
    generate_model_transfer_brief, maybe_compress_for_model_transfer,
    resolve_model_transfer_target, session_requires_model_transfer,
};
pub use lingshu_llm::{
    CanonicalUsage, CostResult, CostSource, CostStatus, PricingEntry, estimate_cost, get_pricing,
};
pub use session_handoff::{
    SESSION_HANDOFF_BUSY_MESSAGE, SESSION_HANDOFF_USAGE, SessionHandoffState, SessionHandoffStatus,
    format_session_handoff_cli_success, format_session_handoff_synthetic_message,
};
pub use steering::{
    SteeringEvent, SteeringKind, SteeringReceiver, SteeringSender, drain_pending_steers,
    steering_channel,
};
pub use state_snapshot::{
    SnapshotManifest, create_pre_update_snapshot, create_quick_snapshot, handle_snapshot_slash,
    list_quick_snapshots, prune_labeled_snapshots, prune_quick_snapshots, restore_quick_snapshot,
    PRE_UPDATE_SNAPSHOT_LABEL,
};
pub use kanban::dispatcher::{
    KanbanDispatchConfig, KanbanDispatchResult, KanbanSpawnRequest, dispatch_once,
};
pub use kanban::notifier::{
    KanbanActivePlatformsFn, KanbanNotifyDeliverFn, KanbanNotifyOutbound,
    format_notifier_message, spawn_kanban_notifier,
};
pub use kanban::reaper::{spawn_kanban_reaper, spawn_kanban_watcher, KanbanSpawnFn};
pub use kanban::auth::{
    check_kanban_token, default_kanban_token_path, ensure_kanban_api_token,
    load_kanban_api_token, resolved_kanban_token_path,
};
pub use kanban::decompose::{
    decompose_outcome_json, decompose_task_by_id, format_decompose_outcome,
    run_auto_decompose_tick, DecomposeOutcome,
};
pub use kanban::orchestration::{
    get_orchestration_settings, patch_orchestration_settings, OrchestrationSettingsPatch,
};
pub use kanban::profile_describer::{
    describe_outcome_json, describe_profile, DescribeProfileOutcome,
};
pub use kanban::profiles::{
    active_profile_name, format_roster_for_prompt, install_root, list_profile_roster,
    load_config_for_profile, normalize_assignee_choice, normalize_profile_name,
    profile_effective_home, profile_exists, profiles_api_json, resolve_default_assignee,
    resolve_orchestrator_profile, valid_assignee_names, write_profile_description,
    write_profile_meta, KanbanProfileEntry,
};
pub use kanban::task_patch::{parse_conflict, patch_kanban_task, TaskPatch, CONFLICT_PREFIX};
pub use kanban::slash::{handle_kanban_slash, handle_kanban_slash_gateway, KanbanNotifyOrigin};
pub use kanban::api as kanban_api;
pub use kanban::workers as kanban_workers;

pub use prompt_builder::{
    PromptBuilder, extract_frontmatter_name, extract_skill_description, invalidate_skills_cache,
    load_memory_sections, load_preloaded_skills, load_skill_summary, strip_yaml_frontmatter,
};
pub use sub_agent_runner::CoreSubAgentRunner;
pub use subagent_registry::{interrupt_subagent, register_subagent, unregister_subagent};
pub use lingshu_mcp::McpHost;

#[inline]
pub fn safe_truncate(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let boundary = (0..=max_bytes)
        .rev()
        .find(|&i| s.is_char_boundary(i))
        .unwrap_or(0);
    &s[..boundary]
}

#[inline]
pub fn safe_char_start(s: &str, start_bytes: usize) -> usize {
    if start_bytes >= s.len() {
        return s.len();
    }
    (start_bytes..=s.len())
        .find(|&i| s.is_char_boundary(i))
        .unwrap_or(s.len())
}