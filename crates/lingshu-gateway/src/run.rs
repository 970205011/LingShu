//! # Gateway runner — boots platform adapters and axum health endpoint
//!
//! WHY axum: Lightweight async HTTP framework that integrates seamlessly
//! with tokio. Used for the health endpoint, webhook inbound routes,
//! and the OpenAI-compatible API server.
//!
//! ```text
//!   Gateway::run()
//!     ├── boot health/API server (axum)
//!     ├── boot platform adapters (tokio::spawn each)
//!     ├── start session cleanup task
//!     └── run message dispatch loop (mpsc receiver)
//! ```

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use lingshu_types::OriginChat;
use futures::FutureExt;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::auth;
use crate::commands::{
    enrich_text_for_skill_slash, format_gateway_insights, gateway_commands_page,
    gateway_help_text, handle_computer_command, handle_insights_command, handle_lsp_command,
    handle_model_command, handle_personality_command, handle_provider_command,
    handle_reasoning_command, handle_resume_command, handle_title_command,
    handle_transfer_model_command, parse_approval_reply, parse_clarify_answer,
    resolve_command_session_agent,
};
use crate::config::GatewayConfig;
use crate::delivery::DeliveryRouter;
use crate::event_processor::GatewayEventProcessor;
use crate::hooks::{HookContext, HookRegistry};
use crate::interactions::{InteractionBroker, PendingInteractionKind, PendingInteractionView};
use crate::media::{
    build_effective_text, incoming_message_is_voice_origin, load_gateway_voice_modes_from,
    maybe_send_voice_reply, save_gateway_voice_modes_to, GatewayVoiceMode,
};
use crate::pairing::PairingStore;
use crate::platform::{IncomingMessage, PlatformAdapter, WebhookDelivery};
use crate::sender::{parse_platform, resolve_target};
use crate::session::{SessionKey, SessionManager};
use lingshu_platform_registry::WebhookPayload;
use crate::voice_delivery::voice_delivery_doctor;
use crate::webhook_subscriptions::{
    default_max_body_bytes, default_rate_limit_per_minute, load_subscriptions, verify_signature,
};
use lingshu_core::{Agent, IsolatedAgentOptions};
use lingshu_types::Role;

fn kanban_notify_platform(name: &str) -> Option<lingshu_types::Platform> {
    match name.trim().to_ascii_lowercase().as_str() {
        "dingtalk" => Some(lingshu_types::Platform::DingTalk),
        "email" => Some(lingshu_types::Platform::Email),
        "feishu" => Some(lingshu_types::Platform::Feishu),
        "wecom" => Some(lingshu_types::Platform::Wecom),
        "weixin" => Some(lingshu_types::Platform::Weixin),
        _ => None,
    }
}

fn persist_skills_write_approval(enabled: bool) -> Result<(), String> {
    lingshu_core::AppConfig::persist_skills_write_approval(enabled).map_err(|e| e.to_string())
}

fn persist_memory_write_approval(enabled: bool) -> Result<(), String> {
    lingshu_core::AppConfig::persist_memory_write_approval(enabled).map_err(|e| e.to_string())
}

fn persist_approvals_mode(mode: lingshu_security::approval::ApprovalMode) -> Result<(), String> {
    lingshu_core::AppConfig::persist_approvals_mode(mode).map_err(|e| e.to_string())
}

fn persist_skills_inline_shell(enabled: bool) -> Result<(), String> {
    lingshu_core::AppConfig::persist_skills_inline_shell(enabled).map_err(|e| e.to_string())
}

fn background_gateway_arg_preview(args_json: &str) -> String {
    const PRIORITY: &[&str] = &[
        "query", "url", "path", "command", "goal", "prompt", "text", "content",
    ];

    let Ok(value) = serde_json::from_str::<serde_json::Value>(args_json) else {
        return String::new();
    };
    let Some(obj) = value.as_object() else {
        return String::new();
    };
    for key in PRIORITY {
        if let Some(text) = obj.get(*key).and_then(|v| v.as_str()) {
            return lingshu_core::safe_truncate(text, 48).to_string();
        }
    }
    String::new()
}

fn background_gateway_tool_label(name: &str, args_json: &str) -> String {
    let preview = background_gateway_arg_preview(args_json);
    if preview.is_empty() {
        name.to_string()
    } else {
        format!("{name}: {preview}")
    }
}

async fn deliver_text_and_media(
    delivery: &DeliveryRouter,
    adapter: Option<Arc<dyn PlatformAdapter>>,
    response: &str,
    platform: lingshu_types::Platform,
    metadata: &crate::platform::MessageMetadata,
) -> anyhow::Result<usize> {
    if let Some(webhook_delivery) = metadata.webhook_delivery.as_ref()
        && should_use_custom_webhook_delivery(platform, webhook_delivery)
    {
        return deliver_webhook_response(delivery, response, webhook_delivery).await;
    }

    let (cleaned, media_refs) = crate::platform::extract_media_from_response(response);
    let text_result = if let Some(text) =
        crate::platform::response_text_after_media_extraction(response, &cleaned, &media_refs)
    {
        delivery
            .deliver(&text, platform, metadata)
            .await
            .map(|_| text.len())?
    } else {
        0
    };

    if !media_refs.is_empty()
        && let Some(adapter) = adapter
    {
        for mref in &media_refs {
            let result = if mref.is_image {
                adapter.send_photo(&mref.path, None, metadata).await
            } else if crate::platform::MediaRef::detect_audio(&mref.path) {
                adapter.send_voice(&mref.path, None, metadata).await
            } else {
                adapter.send_document(&mref.path, None, metadata).await
            };
            if let Err(e) = result {
                tracing::warn!(
                    path = %mref.path,
                    error = %e,
                    "media delivery failed"
                );
            }
        }
    }

    Ok(text_result)
}

fn should_use_custom_webhook_delivery(
    platform: lingshu_types::Platform,
    webhook_delivery: &WebhookDelivery,
) -> bool {
    if platform != lingshu_types::Platform::Webhook {
        return false;
    }
    let deliver = webhook_delivery.deliver.trim();
    !deliver.is_empty()
        && !deliver.eq_ignore_ascii_case("log")
        && !deliver.eq_ignore_ascii_case("origin")
        && !deliver.eq_ignore_ascii_case("webhook")
}

async fn deliver_webhook_response(
    delivery: &DeliveryRouter,
    response: &str,
    webhook_delivery: &WebhookDelivery,
) -> anyhow::Result<usize> {
    let deliver = webhook_delivery.deliver.trim();
    if deliver.eq_ignore_ascii_case("github_comment") {
        let text = crate::platform::extract_media_from_response(response).0;
        return deliver_github_comment(text.trim(), &webhook_delivery.deliver_extra);
    }

    let platform = parse_platform(deliver)
        .ok_or_else(|| anyhow::anyhow!("unknown webhook deliver target '{deliver}'"))?;
    let recipient = webhook_delivery
        .deliver_extra
        .get("chat_id")
        .or_else(|| webhook_delivery.deliver_extra.get("recipient"))
        .map(String::as_str)
        .unwrap_or("");
    let target = resolve_target(platform, deliver, recipient)
        .map_err(|err| anyhow::anyhow!("webhook delivery target error: {err}"))?;
    let thread_id = webhook_delivery
        .deliver_extra
        .get("thread_id")
        .or_else(|| webhook_delivery.deliver_extra.get("message_thread_id"))
        .filter(|value| !value.trim().is_empty())
        .cloned()
        .or(target.thread_id.clone());
    let metadata = crate::platform::MessageMetadata {
        channel_id: Some(target.channel_id),
        thread_id,
        ..Default::default()
    };
    delivery.deliver(response, platform, &metadata).await?;
    Ok(response.len())
}

fn deliver_github_comment(
    content: &str,
    extra: &BTreeMap<String, String>,
) -> anyhow::Result<usize> {
    let repo = extra
        .get("repo")
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| anyhow::anyhow!("github_comment delivery requires deliver_extra.repo"))?;
    let pr_number = extra
        .get("pr_number")
        .or_else(|| extra.get("issue_number"))
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| {
            anyhow::anyhow!("github_comment delivery requires deliver_extra.pr_number")
        })?;

    let result = Command::new("gh")
        .args([
            "pr", "comment", pr_number, "--repo", repo, "--body", content,
        ])
        .output()
        .map_err(|error| {
            anyhow::anyhow!("failed to run gh for github_comment delivery: {error}")
        })?;
    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr).trim().to_string();
        anyhow::bail!(
            "github_comment delivery failed: {}",
            if stderr.is_empty() {
                format!("gh exited with {}", result.status)
            } else {
                stderr
            }
        );
    }
    Ok(content.len())
}

fn delivery_recipient(chat_id: &str, thread_id: Option<&str>) -> String {
    match thread_id.filter(|thread_id| !thread_id.is_empty()) {
        Some(thread_id) => format!("{chat_id}:{thread_id}"),
        None => chat_id.to_string(),
    }
}

fn message_origin_recipient(msg: &IncomingMessage) -> String {
    let chat_id = msg
        .channel_id
        .as_deref()
        .or(msg.metadata.channel_id.as_deref())
        .unwrap_or(msg.user_id.as_str());
    let thread_id = msg
        .thread_id
        .as_deref()
        .or(msg.metadata.thread_id.as_deref());
    delivery_recipient(chat_id, thread_id)
}

fn extract_stream_fallback_response(
    messages: &[lingshu_types::Message],
    baseline_len: usize,
) -> Option<String> {
    messages
        .iter()
        .skip(baseline_len)
        .rev()
        .find(|message| message.role == Role::Assistant)
        .or_else(|| {
            messages
                .iter()
                .rev()
                .find(|message| message.role == Role::Assistant)
        })
        .map(|message| message.text_content())
        .filter(|text| !text.trim().is_empty())
}

fn panic_payload_message(payload: &(dyn std::any::Any + Send)) -> &str {
    if let Some(message) = payload.downcast_ref::<&'static str>() {
        message
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.as_str()
    } else {
        "unknown panic payload"
    }
}

/// Shared gateway state, passed to axum handlers via State extractor.
#[derive(Clone)]
pub struct GatewayState {
    pub session_manager: Arc<SessionManager>,
    pub hook_registry: Arc<HookRegistry>,
    pub message_tx: mpsc::Sender<IncomingMessage>,
    pub cancel: CancellationToken,
    pub agent: Option<Arc<Agent>>,
    pub gateway_host: String,
    webhook_ingress: Arc<tokio::sync::Mutex<WebhookIngressState>>,
}

#[derive(Default)]
struct WebhookIngressState {
    seen_deliveries: HashMap<String, Instant>,
    route_windows: HashMap<String, Vec<Instant>>,
}

impl WebhookIngressState {
    fn prune(&mut self, now: Instant, ttl: Duration) {
        self.seen_deliveries
            .retain(|_, seen_at| now.duration_since(*seen_at) <= ttl);
        for timestamps in self.route_windows.values_mut() {
            timestamps.retain(|seen_at| now.duration_since(*seen_at) <= Duration::from_secs(60));
        }
    }

    fn is_duplicate(&mut self, key: &str, now: Instant, ttl: Duration) -> bool {
        if let Some(previous) = self.seen_deliveries.get(key).copied()
            && now.duration_since(previous) <= ttl
        {
            return true;
        }
        self.seen_deliveries.insert(key.to_string(), now);
        false
    }

    fn exceeds_rate_limit(&mut self, route: &str, limit_per_minute: u32, now: Instant) -> bool {
        let bucket = self.route_windows.entry(route.to_string()).or_default();
        bucket.retain(|seen_at| now.duration_since(*seen_at) <= Duration::from_secs(60));
        if limit_per_minute > 0 && bucket.len() >= limit_per_minute as usize {
            return true;
        }
        bucket.push(now);
        false
    }
}

/// The main gateway service.
pub struct Gateway {
    config: GatewayConfig,
    adapters: Vec<Arc<dyn PlatformAdapter>>,
    session_manager: Arc<SessionManager>,
    delivery_router: Arc<DeliveryRouter>,
    hook_registry: Arc<HookRegistry>,
    cancel: CancellationToken,
    agent: Option<Arc<Agent>>,
    running_sessions: Arc<tokio::sync::Mutex<HashMap<String, CancellationToken>>>,
    pending_messages: Arc<tokio::sync::Mutex<HashMap<String, IncomingMessage>>>,
    last_messages: Arc<tokio::sync::Mutex<HashMap<String, String>>>,
    pending_session_resets: Arc<tokio::sync::Mutex<HashSet<String>>>,
    interaction_broker: Arc<InteractionBroker>,
    voice_modes: Arc<tokio::sync::Mutex<HashMap<String, GatewayVoiceMode>>>,
    voice_mode_path: PathBuf,
    pairing_store: Arc<PairingStore>,
    steer_senders: Arc<tokio::sync::Mutex<HashMap<String, lingshu_core::SteeringSender>>>,
}

impl Gateway {
    pub fn new(config: GatewayConfig, cancel: CancellationToken) -> Self {
        let session_manager = Arc::new(SessionManager::new(config.idle_timeout()));

        let mut hook_registry = HookRegistry::new();
        hook_registry.discover_and_load();

        Self {
            config,
            adapters: Vec::new(),
            session_manager,
            delivery_router: Arc::new(DeliveryRouter::new()),
            hook_registry: Arc::new(hook_registry),
            cancel,
            agent: None,
            running_sessions: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            pending_messages: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            last_messages: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            pending_session_resets: Arc::new(tokio::sync::Mutex::new(HashSet::new())),
            interaction_broker: InteractionBroker::new(),
            voice_modes: Arc::new(tokio::sync::Mutex::new(load_gateway_voice_modes_from(
                &lingshu_core::lingshu_home().join("gateway_voice_mode.json"),
            ))),
            voice_mode_path: lingshu_core::lingshu_home().join("gateway_voice_mode.json"),
            pairing_store: Arc::new(PairingStore::new()),
            steer_senders: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
        }
    }

    pub fn add_adapter(&mut self, adapter: Arc<dyn PlatformAdapter>) {
        self.adapters.push(adapter);
    }

    pub fn set_agent(&mut self, agent: Arc<Agent>) {
        self.agent = Some(agent);
    }

    pub fn set_hooks(&mut self, registry: HookRegistry) {
        self.hook_registry = Arc::new(registry);
    }

    pub fn set_delivery(&mut self, router: DeliveryRouter) {
        self.delivery_router = Arc::new(router);
    }

    async fn set_voice_mode(&self, chat_key: &str, mode: GatewayVoiceMode) -> anyhow::Result<()> {
        let snapshot = {
            let mut voice_modes = self.voice_modes.lock().await;
            voice_modes.insert(chat_key.to_string(), mode);
            voice_modes.clone()
        };
        save_gateway_voice_modes_to(&self.voice_mode_path, &snapshot)
    }

    async fn voice_mode_for(&self, chat_key: &str) -> GatewayVoiceMode {
        self.voice_modes
            .lock()
            .await
            .get(chat_key)
            .copied()
            .unwrap_or(GatewayVoiceMode::Off)
    }

    async fn handle_voice_command(&self, msg: &IncomingMessage, chat_key: &str) -> String {
        let args = msg.get_command_args().trim().to_ascii_lowercase();
        match args.as_str() {
            "on" | "enable" => match self.set_voice_mode(chat_key, GatewayVoiceMode::VoiceOnly).await {
                Ok(()) => "Voice mode enabled.\nI'll reply with audio when you send a voice message.\nUse /voice tts to get spoken replies for every message.".into(),
                Err(error) => format!("Failed to persist voice mode: {error}"),
            },
            "tts" => match self.set_voice_mode(chat_key, GatewayVoiceMode::All).await {
                Ok(()) => "Auto-TTS enabled.\nAll replies in this chat will include an audio response when TTS is available.".into(),
                Err(error) => format!("Failed to persist voice mode: {error}"),
            },
            "off" | "disable" => match self.set_voice_mode(chat_key, GatewayVoiceMode::Off).await {
                Ok(()) => "Voice mode disabled. Text-only replies.".into(),
                Err(error) => format!("Failed to persist voice mode: {error}"),
            },
            "status" => {
                let mode = self.voice_mode_for(chat_key).await;
                format!(
                    "Voice mode: {}\n\
                     Platform delivery: {}\n\
                     /voice on   - speak replies only for voice-originating messages\n\
                     /voice tts  - speak replies for all messages\n\
                     /voice off  - disable spoken replies\n\
                     /voice doctor - show platform voice delivery diagnostics",
                    mode.label(),
                    msg.platform
                )
            }
            "doctor" => voice_delivery_doctor(msg.platform),
            "" => {
                let current = self.voice_mode_for(chat_key).await;
                let next = if current == GatewayVoiceMode::Off {
                    GatewayVoiceMode::VoiceOnly
                } else {
                    GatewayVoiceMode::Off
                };
                match self.set_voice_mode(chat_key, next).await {
                    Ok(()) => format!("Voice mode: {}", next.label()),
                    Err(error) => format!("Failed to persist voice mode: {error}"),
                }
            }
            _ => {
                "Usage: /voice [on|off|tts|status|doctor]\n\
                 `on` speaks replies to voice messages only. `tts` speaks every reply."
                    .into()
            }
        }
    }

    async fn session_is_running(&self, session_key: &str) -> bool {
        self.running_sessions.lock().await.contains_key(session_key)
    }

    async fn clear_pending_goal_continuation(&self, session_key: &str) {
        let mut pending = self.pending_messages.lock().await;
        if pending
            .get(session_key)
            .is_some_and(|msg| lingshu_core::is_goal_continuation_text(&msg.text))
        {
            pending.remove(session_key);
        }
    }

    async fn handle_sethome_command(&self, _msg: &IncomingMessage) -> String {
        "Home channel configuration is not supported for the current platform set.\n\
        Available platforms: dingtalk, feishu, wecom, weixin, email."
            .into()
    }

    fn is_user_authorized(&self, msg: &IncomingMessage) -> auth::AuthResult {
        auth::check_authorization(
            msg.platform,
            &msg.user_id,
            msg.chat_type,
            self.config.group_policy,
            Some(&self.pairing_store),
        )
    }

    pub async fn build_sender(&self) -> Arc<dyn lingshu_tools::GatewaySender> {
        let mut router = DeliveryRouter::new();
        for adapter in &self.adapters {
            router.register(adapter.clone());
        }
        let state_db = match self.agent.as_ref() {
            Some(agent) => agent.state_db_handle(),
            None => None,
        };
        Arc::new(crate::sender::GatewaySenderBridge::new(
            Arc::new(router),
            state_db,
        ))
    }

    pub async fn run(&self) -> anyhow::Result<()> {
        crate::clarify_wiring::install_interaction_broker(self.interaction_broker.clone());
        let (tx, mut rx) = mpsc::channel::<IncomingMessage>(256);
        let mut delivery_router = DeliveryRouter::new();

        let platform_names: Vec<String> = self
            .adapters
            .iter()
            .map(|a| format!("{:?}", a.platform()).to_lowercase())
            .collect();
        self.hook_registry
            .emit(
                "gateway:startup",
                &HookContext::new("gateway:startup")
                    .with_value("platforms", serde_json::json!(platform_names)),
            )
            .await;

        tracing::info!(
            adapters = self.adapters.len(),
            bind = %self.config.bind_addr(),
            group_policy = %self.config.group_policy,
            unauthorized_dm = ?self.config.unauthorized_dm_behavior,
            "starting gateway"
        );

        for adapter in &self.adapters {
            let platform_id = format!("{:?}", adapter.platform()).to_lowercase();
            let posture = auth::analyze_platform_security(
                &platform_id,
                self.config.group_policy,
                Some(&self.pairing_store),
            );
            if posture.access_mode.is_secure() {
                tracing::info!(
                    platform = %posture.platform,
                    access = %posture.access_mode.label(),
                    groups = %posture.group_policy,
                    allowlisted = posture.allowlisted_count,
                    paired = posture.paired_count,
                    "platform security posture"
                );
            } else {
                tracing::warn!(
                    platform = %posture.platform,
                    access = %posture.access_mode.label(),
                    groups = %posture.group_policy,
                    allowlisted = posture.allowlisted_count,
                    paired = posture.paired_count,
                    "platform security posture — OPEN ACCESS"
                );
            }
            for w in &posture.warnings {
                tracing::warn!(platform = %posture.platform, "{w}");
            }
        }

        if let Some(agent) = self.agent.clone()
            && let Some(db) = agent.state_db_handle()
        {
            let watcher = crate::platform_handoff::SessionHandoffWatcher::new(
                db,
                self.session_manager.clone(),
                agent,
                self.adapters.clone(),
                self.cancel.clone(),
            );
            tokio::spawn(async move {
                watcher.run().await;
            });
        }

        let ec_config = lingshu_core::AppConfig::load().unwrap_or_default();
        if ec_config.kanban.enabled && ec_config.kanban.dispatch_in_gateway {
            let home = lingshu_core::lingshu_home();
            let interval = ec_config.kanban.reclaim_interval_secs as u64;
            let dispatch_cfg =
                lingshu_core::KanbanDispatchConfig::from_kanban_config(&ec_config.kanban);
            if let Some(agent) = self.agent.clone() {
                let failure_limit = ec_config.kanban.failure_limit;
                let kanban_home = home.clone();
                let spawn_agent = agent.clone();
                let install_root = lingshu_core::install_root();
                let spawn_fn: lingshu_core::KanbanSpawnFn = Arc::new(move |req| {
                    let agent = spawn_agent.clone();
                    let kanban_home = kanban_home.clone();
                    let install_root = install_root.clone();
                    let worker_id = req.worker_id.clone();
                    let task_id = req.task_id.clone();
                    let assignee = req.assignee.clone();
                    tokio::spawn(async move {
                        let Ok(child) = agent
                            .fork_isolated(IsolatedAgentOptions {
                                session_id: Some(format!("kb-{}", req.task_id)),
                                kanban_task_id: Some(req.task_id.clone()),
                                profile: Some(assignee),
                                install_root: Some(install_root),
                                quiet_mode: Some(true),
                                ..Default::default()
                            })
                            .await
                        else {
                            let _ = tokio::task::spawn_blocking({
                                let kanban_home = kanban_home.clone();
                                let task_id = task_id.clone();
                                let worker_id = worker_id.clone();
                                move || {
                                    if let Ok(db) =
                                        lingshu_state::KanbanDb::open_default(Some(&kanban_home))
                                    {
                                        let _ = db.handle_worker_failure(
                                            &task_id,
                                            &worker_id,
                                            "fork_isolated failed",
                                            failure_limit,
                                        );
                                    }
                                }
                            })
                            .await;
                            return;
                        };
                        let child = Arc::new(child);
                        lingshu_core::ids::kanban::workers::register_worker(&task_id, &child);
                        let body = req.body.as_deref().unwrap_or("");
                        let prompt = if req.worker_context.trim().is_empty() {
                            format!(
                                "[KANBAN WORKER] Task `{}` — {}\n{body}\n\n\
                                 Use kanban_show for context. Call kanban_complete when done \
                                 or kanban_block if you need human input.",
                                req.task_id, req.title
                            )
                        } else {
                            format!(
                                "{}\n\n---\n\n\
                                 Call kanban_complete when done or kanban_block if you need human input.",
                                req.worker_context.trim()
                            )
                        };
                        let chat_err = child.chat(&prompt).await.is_err();
                        lingshu_core::ids::kanban::workers::unregister_worker(&task_id);
                        if chat_err {
                            let _ = tokio::task::spawn_blocking({
                                let kanban_home = kanban_home.clone();
                                let task_id = task_id.clone();
                                let worker_id = worker_id.clone();
                                move || {
                                    if let Ok(db) =
                                        lingshu_state::KanbanDb::open_default(Some(&kanban_home))
                                    {
                                        let _ = db.handle_worker_failure(
                                            &task_id,
                                            &worker_id,
                                            "worker chat failed",
                                            failure_limit,
                                        );
                                    }
                                }
                            })
                            .await;
                        }
                    });
                    true
                });
                let _kanban_watcher = lingshu_core::spawn_kanban_watcher(
                    home.clone(),
                    interval,
                    dispatch_cfg,
                    Some(spawn_fn),
                );
                if ec_config.kanban.auto_decompose {
                    let agent = agent.clone();
                    let kanban_home = home;
                    tokio::spawn(async move {
                        let mut tick = tokio::time::interval(std::time::Duration::from_secs(interval.max(15)));
                        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                        loop {
                            tick.tick().await;
                            let cfg = lingshu_core::AppConfig::load().unwrap_or_default();
                            if !cfg.kanban.enabled || !cfg.kanban.auto_decompose {
                                continue;
                            }
                            let provider = agent.provider_handle().await;
                            let model = agent.model().await;
                            let n = lingshu_core::run_auto_decompose_tick(
                                &kanban_home,
                                provider,
                                &model,
                                &cfg,
                            )
                            .await;
                            if n > 0 {
                                tracing::info!(decomposed = n, "kanban: auto-decompose tick");
                            }
                        }
                    });
                }
            } else {
                let _kanban_watcher = lingshu_core::spawn_kanban_reaper(home, interval);
            }
            tracing::info!(
                "kanban dispatch enabled in gateway"
            );
        }

        for adapter in &self.adapters {
            delivery_router.register(adapter.clone());
        }

        let delivery_router = Arc::new(delivery_router);

        let gateway_state = GatewayState {
            session_manager: self.session_manager.clone(),
            hook_registry: self.hook_registry.clone(),
            message_tx: tx.clone(),
            cancel: self.cancel.clone(),
            agent: self.agent.clone(),
            gateway_host: self.config.bind_addr().to_string(),
            webhook_ingress: Arc::new(tokio::sync::Mutex::new(WebhookIngressState::default())),
        };

        let router = Router::new()
            .route("/healthz", get(health_endpoint))
            .route("/help", get(gateway_help_endpoint))
            .route("/api/webhook/:platform", post(webhook_incoming))
            .route("/api/webhook/:platform/:route", post(webhook_incoming))
            .route("/api/dynamic-webhook", post(dynamic_webhook_incoming))
            .route("/api/sethome", post(sethome_command_handler))
            .route("/api/voice-mode", get(voice_mode_handler))
            .route("/api/voice-mode", patch(voice_mode_handler))
            .route("/api/commands", get(commands_endpoint))
            .route("/api/commands/:page", get(commands_endpoint))
            .route("/api/pairing", post(pairing_endpoint))
            .route("/api/insights", get(insights_endpoint))
            .route("/api/lsp", get(lsp_endpoint))
            .route("/api/lsp", patch(lsp_endpoint))
            .route("/api/model", get(model_endpoint))
            .route("/api/model", post(model_endpoint))
            .route("/api/provider", get(provider_endpoint))
            .route("/api/reasoning", get(reasoning_endpoint))
            .route("/api/reasoning", post(reasoning_endpoint))
            .route("/api/personality", get(personality_endpoint))
            .route("/api/personality", post(personality_endpoint))
            .route("/api/resume", post(resume_endpoint))
            .route("/api/title", post(title_endpoint))
            .route("/api/computer", get(computer_endpoint))
            .route("/api/computer", post(computer_endpoint))
            .route("/api/transfer-model", post(transfer_model_endpoint))
            .route("/api/skills/write-approval", patch(skills_write_approval_endpoint))
            .route("/api/memory/write-approval", patch(memory_write_approval_endpoint))
            .route("/api/approvals-mode", patch(approvals_mode_endpoint))
            .route("/api/skills/inline-shell", patch(skills_inline_shell_endpoint))
            .with_state(gateway_state);

        let bind_addr = self.config.bind_addr();
        let listener = match tokio::net::TcpListener::bind(&bind_addr).await {
            Ok(listener) => listener,
            Err(e) => {
                tracing::error!(error = %e, addr = %bind_addr, "failed to bind");
                anyhow::bail!("gateway failed to bind {bind_addr}: {e}");
            }
        };
        tracing::info!(addr = %bind_addr, "gateway HTTP server listening");

        let server = axum::serve(listener, router.into_make_service());

        tokio::spawn(async move {
            server.await.unwrap();
        });

        for adapter in &self.adapters {
            let tx = tx.clone();
            let adapter = adapter.clone();
            let cancel = self.cancel.clone();
            tokio::spawn(async move {
                loop {
                    if cancel.is_cancelled() {
                        break;
                    }
                    match adapter.start(tx.clone()).await {
                        Ok(_) => {
                            tracing::info!(platform = ?adapter.platform(), "platform adapter exited");
                            break;
                        }
                        Err(e) => {
                            tracing::error!(platform = ?adapter.platform(), error = %e, "platform adapter failed, retrying");
                            tokio::time::sleep(Duration::from_secs(5)).await;
                        }
                    }
                }
            });
        }

        let session_manager_clone = self.session_manager.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(60));
            loop {
                interval.tick().await;
                session_manager_clone.cleanup_expired().await;
            }
        });

        loop {
            tokio::select! {
                msg = rx.recv() => {
                    let Some(msg) = msg else {
                        tracing::info!("gateway message channel closed");
                        break;
                    };
                    self.dispatch_message(msg, delivery_router.clone()).await;
                }
                _ = self.cancel.cancelled() => {
                    tracing::info!("gateway shutting down");
                    break;
                }
            }
        }

        Ok(())
    }

    async fn dispatch_message(&self, msg: IncomingMessage, delivery: Arc<DeliveryRouter>) {
        let session_key = message_origin_recipient(&msg);
        let chat_key = session_key.clone();

        if let Some(approval) = parse_approval_reply(&msg.text) {
            let _ = self.interaction_broker.resolve_oldest_approval(&chat_key, approval).await;
            return;
        }

        if let Some(pending) = self.interaction_broker.peek(&chat_key).await {
            if let PendingInteractionKind::Clarify { choices, .. } = &pending.kind {
                let choices_ref: &[String] = choices.as_deref().unwrap_or(&[]);
                let reply = parse_clarify_answer(&msg.text, choices_ref);
                let _ = self.interaction_broker.resolve_oldest_clarify(&chat_key, reply).await;
                return;
            }
        }

        let auth_result = self.is_user_authorized(&msg);
        if !auth_result.is_allowed() {
            tracing::warn!(user = %msg.user_id, platform = ?msg.platform, "gateway access denied");
            if self.config.unauthorized_dm_behavior != lingshu_core::UnauthorizedDmBehavior::Ignore {
                let reason_str = match auth_result {
                    crate::auth::AuthResult::Denied(crate::auth::AuthReason::NoAllowlistDeny) => "No allowlist configured.",
                    crate::auth::AuthResult::Denied(crate::auth::AuthReason::NotInAllowlist) => "User not in allowlist.",
                    crate::auth::AuthResult::Denied(crate::auth::AuthReason::GroupPolicyDeny) => "Group messages are disabled.",
                    crate::auth::AuthResult::Denied(_) => "Unauthorized.",
                    _ => "",
                };
                let response = if reason_str.is_empty() {
                    "Access denied.".into()
                } else {
                    format!("Access denied. {}", reason_str)
                };
                let _ = delivery.deliver(&response, msg.platform, &msg.metadata).await;
            }
            return;
        }

        if msg.text.trim().starts_with('/') {
            let response = self.handle_command(&msg, &session_key).await;
            let _ = delivery.deliver(&response, msg.platform, &msg.metadata).await;
            return;
        }

        let Some(agent) = self.agent.as_ref().cloned() else {
            tracing::warn!("no agent configured for gateway");
            return;
        };

        if self.session_is_running(&session_key).await {
            let mut pending = self.pending_messages.lock().await;
            pending.insert(session_key.clone(), msg);
            return;
        }

        let session_lookup = SessionKey::new(msg.platform, &msg.user_id, msg.channel_id.as_deref().or(msg.metadata.channel_id.as_deref()));
        let session = match self.session_manager.resolve(&session_lookup, &agent, OriginChat::new(msg.platform.to_string(), chat_key.clone())).await {
            Ok(s) => s,
            Err(e) => {
                tracing::error!(error = %e, "failed to resolve session");
                let _ = delivery.deliver("Failed to resolve session.", msg.platform, &msg.metadata).await;
                return;
            }
        };

        let running = self.running_sessions.lock().await.insert(session_key.clone(), CancellationToken::new());

        let session_clone = session.clone();
        let delivery_clone = delivery.clone();
        let hook_registry = self.hook_registry.clone();
        let interaction_broker = self.interaction_broker.clone();
        let pending_messages = self.pending_messages.clone();
        let pending_session_resets = self.pending_session_resets.clone();
        let last_messages = self.last_messages.clone();
        let steer_senders = self.steer_senders.clone();
        let voice_modes = self.voice_modes.clone();
        let voice_mode_path = self.voice_mode_path.clone();
        let msg_clone = msg.clone();
        let running_sessions_clone = self.running_sessions.clone();

        tokio::spawn(async move {
            let effective_text = build_effective_text(&session_clone.read().await.agent, &msg_clone).await;

            let mut guard = session_clone.write().await;
            guard.touch();
            let agent = guard.agent.clone();
            drop(guard);

            let platform_name = msg.platform.to_string();
            let origin_chat_id = message_origin_recipient(&msg);

            let response_result = match delivery_clone.get_adapter(msg.platform) {
                Some(adapter_arc) => {
                    let baseline_len = agent.messages().await.len();
                    let fallback_adapter = Arc::clone(&adapter_arc);
                    let (processor, event_tx, consumer) = GatewayEventProcessor::new(
                        adapter_arc,
                        msg.metadata.clone(),
                        Default::default(),
                        hook_registry,
                        interaction_broker,
                        session_key.clone(),
                    );

                    let already_sent = consumer.already_sent_flag();
                    let consumer_task = tokio::spawn(consumer.run());
                    let processor_task = tokio::spawn(processor.run());

                    let agent_result = agent
                        .chat_streaming_with_origin(&effective_text, &platform_name, &origin_chat_id, event_tx)
                        .await;

                    let _ = processor_task.await;
                    let _ = consumer_task.await;

                    if agent_result.is_err() {
                        Err(anyhow::anyhow!("{}", agent_result.err().unwrap()))
                    } else if already_sent.load(std::sync::atomic::Ordering::Relaxed) {
                        Ok(0)
                    } else {
                        let final_messages = agent.messages().await;
                        if let Some(response) = extract_stream_fallback_response(&final_messages, baseline_len) {
                            let mut delivery = DeliveryRouter::new();
                            delivery.register(Arc::clone(&fallback_adapter));
                            deliver_text_and_media(
                                &delivery,
                                Some(fallback_adapter),
                                &response,
                                msg.platform,
                                &msg.metadata,
                            )
                            .await
                        } else {
                            Err(anyhow::anyhow!("gateway streaming completed without delivering a response"))
                        }
                    }
                }
                None => match agent
                    .chat_with_origin(&effective_text, &platform_name, &origin_chat_id)
                    .await
                {
                    Ok(response) => deliver_text_and_media(
                        &delivery_clone,
                        None,
                        &response,
                        msg.platform,
                        &msg.metadata,
                    )
                    .await,
                    Err(e) => Err(anyhow::anyhow!("{}", e)),
                },
            };

            match response_result {
                Ok(_) => {
                    let voice_mode = voice_modes.lock().await.get(&chat_key).copied().unwrap_or(GatewayVoiceMode::Off);
                    if let Some(response_text) = agent.messages().await.iter()
                        .rev()
                        .find(|m| m.role == Role::Assistant)
                        .map(|m| m.text_content())
                        .filter(|t| !t.trim().is_empty())
                    {
                        let _ = maybe_send_voice_reply(&agent, None, &msg, &response_text, voice_mode).await;
                    }
                }
                Err(e) => {
                    tracing::warn!(error = %e, "gateway dispatch failed");
                }
            }

            {
                let mut running = running_sessions_clone.lock().await;
                running.remove(&session_key);
            }

            {
                let mut pending = pending_messages.lock().await;
                if let Some(pending_msg) = pending.remove(&session_key) {
                    let _ = delivery_clone.deliver("Processing previous message...", pending_msg.platform, &pending_msg.metadata).await;
                }
            }
        });
    }

    async fn handle_command(&self, msg: &IncomingMessage, session_key: &str) -> String {
        let command = msg.text.trim_start().split_whitespace().next().unwrap_or("").to_lowercase();
        match command.as_str() {
            "/help" => gateway_help_text(),
            "/commands" => {
                let page: usize = msg.get_command_args().trim().parse().unwrap_or(1);
                gateway_commands_page(page)
            }
            "/computer" => handle_computer_command(msg),
            "/insights" => {
                let Some(agent) = self.agent.as_ref().map(|a| a.clone()) else {
                    return "No agent configured.".into();
                };
                handle_insights_command(&agent, msg).await
            }
            "/lsp" => {
                let Some(base_agent) = self.agent.as_ref() else {
                    return "No agent configured.".into();
                };
                let Ok(agent) = resolve_command_session_agent(
                    base_agent,
                    &self.session_manager,
                    msg,
                    session_key,
                ).await else {
                    return "No agent configured.".into();
                };
                handle_lsp_command(&agent, msg).await
            }
            "/model" => {
                let Some(base_agent) = self.agent.as_ref() else {
                    return "No agent configured.".into();
                };
                let Ok(agent) = resolve_command_session_agent(
                    base_agent,
                    &self.session_manager,
                    msg,
                    session_key,
                ).await else {
                    return "No agent configured.".into();
                };
                handle_model_command(&agent, msg).await
            }
            "/provider" => {
                let Some(base_agent) = self.agent.as_ref() else {
                    return "No agent configured.".into();
                };
                let Ok(agent) = resolve_command_session_agent(
                    base_agent,
                    &self.session_manager,
                    msg,
                    session_key,
                ).await else {
                    return "No agent configured.".into();
                };
                handle_provider_command(&agent).await
            }
            "/reasoning" => {
                let Some(base_agent) = self.agent.as_ref() else {
                    return "No agent configured.".into();
                };
                let Ok(agent) = resolve_command_session_agent(
                    base_agent,
                    &self.session_manager,
                    msg,
                    session_key,
                ).await else {
                    return "No agent configured.".into();
                };
                handle_reasoning_command(&agent, msg).await
            }
            "/personality" => {
                let Some(base_agent) = self.agent.as_ref() else {
                    return "No agent configured.".into();
                };
                let Ok(agent) = resolve_command_session_agent(
                    base_agent,
                    &self.session_manager,
                    msg,
                    session_key,
                ).await else {
                    return "No agent configured.".into();
                };
                handle_personality_command(&agent, msg).await
            }
            "/resume" => {
                let Some(base_agent) = self.agent.as_ref() else {
                    return "No agent configured.".into();
                };
                let Ok(agent) = resolve_command_session_agent(
                    base_agent,
                    &self.session_manager,
                    msg,
                    session_key,
                ).await else {
                    return "No agent configured.".into();
                };
                handle_resume_command(&agent, msg).await
            }
            "/title" => {
                let Some(base_agent) = self.agent.as_ref() else {
                    return "No agent configured.".into();
                };
                let Ok(agent) = resolve_command_session_agent(
                    base_agent,
                    &self.session_manager,
                    msg,
                    session_key,
                ).await else {
                    return "No agent configured.".into();
                };
                handle_title_command(&agent, msg).await
            }
            "/transfer-model" => {
                let Some(base_agent) = self.agent.as_ref() else {
                    return "No agent configured.".into();
                };
                let Ok(agent) = resolve_command_session_agent(
                    base_agent,
                    &self.session_manager,
                    msg,
                    session_key,
                ).await else {
                    return "No agent configured.".into();
                };
                handle_transfer_model_command(&agent, msg).await
            }
            "/voice" => self.handle_voice_command(msg, session_key).await,
            "/sethome" => self.handle_sethome_command(msg).await,
            _ => format!("Unknown command '{}'. Use /help for available commands.", command),
        }
    }
}

async fn health_endpoint() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn gateway_help_endpoint() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "help": gateway_help_text() }))
}

async fn commands_endpoint(
    State(state): State<GatewayState>,
    AxumPath(page): AxumPath<Option<usize>>,
) -> Json<serde_json::Value> {
    let page = page.unwrap_or(1);
    let commands = gateway_commands_page(page);
    Json(serde_json::json!({ "commands": commands }))
}

async fn webhook_incoming(
    State(state): State<GatewayState>,
    Json(payload): Json<WebhookPayload>,
) -> Json<serde_json::Value> {
    let msg = lingshu_platform_registry::WebhookAdapter::parse_incoming(&payload);
    match state.message_tx.send(msg).await {
        Ok(()) => Json(serde_json::json!({"status": "queued"})),
        Err(_) => Json(serde_json::json!({"status": "error", "message": "gateway channel full"})),
    }
}

async fn dynamic_webhook_incoming(
    State(state): State<GatewayState>,
    Json(payload): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let Ok(payload) = serde_json::from_value::<lingshu_platform_registry::WebhookPayload>(payload) else {
        return Json(serde_json::json!({"status": "error", "message": "invalid payload"}));
    };
    let msg = lingshu_platform_registry::WebhookAdapter::parse_incoming(&payload);
    match state.message_tx.send(msg).await {
        Ok(()) => Json(serde_json::json!({"status": "queued"})),
        Err(_) => Json(serde_json::json!({"status": "error", "message": "gateway channel full"})),
    }
}

async fn sethome_command_handler(
    State(state): State<GatewayState>,
    Json(payload): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let user_id = payload.get("user_id").and_then(|v| v.as_str()).unwrap_or("");
    let msg = IncomingMessage {
        user_id: user_id.to_string(),
        platform: lingshu_types::Platform::Webhook,
        ..Default::default()
    };
    let response = state.agent.as_ref().map(|_| state.agent.as_ref().unwrap().clone()).ok_or_else(|| "No agent configured.".to_string()).and_then(|_| {
        Ok(state.agent.as_ref().unwrap().clone())
    }).map(|_| {
        state.agent.as_ref().unwrap().clone()
    }).map_err(|e| e).map(|_| {
        "Not implemented".to_string()
    });
    Json(serde_json::json!({ "response": response.unwrap_or_else(|e| e) }))
}

async fn voice_mode_handler(
    State(state): State<GatewayState>,
    AxumPath(_): AxumPath<Option<String>>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn pairing_endpoint(
    State(state): State<GatewayState>,
    Json(payload): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let code = payload.get("code").and_then(|v| v.as_str()).unwrap_or("");
    let result = if state.agent.is_some() {
        Ok("Pairing not implemented in this context".to_string())
    } else {
        Err("No agent configured.".to_string())
    };
    Json(serde_json::json!({ "result": result.unwrap_or_else(|e| e) }))
}

async fn insights_endpoint(
    State(state): State<GatewayState>,
) -> Json<serde_json::Value> {
    let result = if let Some(agent) = &state.agent {
        let snapshot = agent.session_snapshot().await;
        format_gateway_insights(&snapshot, None, None)
    } else {
        "No agent configured.".to_string()
    };
    Json(serde_json::json!({ "insights": result }))
}

async fn lsp_endpoint(
    State(state): State<GatewayState>,
) -> Json<serde_json::Value> {
    let result = if let Some(agent) = &state.agent {
        lingshu_core::AppConfig::lsp_status_summary(&agent.lsp_config().await)
    } else {
        "No agent configured.".to_string()
    };
    Json(serde_json::json!({ "status": result }))
}

async fn model_endpoint(
    State(state): State<GatewayState>,
) -> Json<serde_json::Value> {
    let result = if let Some(agent) = &state.agent {
        agent.model().await
    } else {
        "No agent configured.".to_string()
    };
    Json(serde_json::json!({ "model": result }))
}

async fn provider_endpoint(
    State(state): State<GatewayState>,
) -> Json<serde_json::Value> {
    let result = if let Some(agent) = &state.agent {
        let model = agent.model().await;
        model.split('/').next().unwrap_or("unknown").to_string()
    } else {
        "No agent configured.".to_string()
    };
    Json(serde_json::json!({ "provider": result }))
}

async fn reasoning_endpoint(
    State(state): State<GatewayState>,
) -> Json<serde_json::Value> {
    let result = "Usage: POST with level parameter (low/medium/high)".to_string();
    Json(serde_json::json!({ "result": result }))
}

async fn personality_endpoint(
    State(state): State<GatewayState>,
) -> Json<serde_json::Value> {
    let result = "Usage: POST with name parameter".to_string();
    Json(serde_json::json!({ "result": result }))
}

async fn resume_endpoint(
    State(state): State<GatewayState>,
) -> Json<serde_json::Value> {
    let result = "Usage: POST with session-id-or-title parameter".to_string();
    Json(serde_json::json!({ "result": result }))
}

async fn title_endpoint(
    State(state): State<GatewayState>,
) -> Json<serde_json::Value> {
    let result = "Usage: POST with title parameter".to_string();
    Json(serde_json::json!({ "result": result }))
}

async fn computer_endpoint(
    State(state): State<GatewayState>,
) -> Json<serde_json::Value> {
    let result = "Usage: POST with command parameter".to_string();
    Json(serde_json::json!({ "result": result }))
}

async fn transfer_model_endpoint(
    State(state): State<GatewayState>,
) -> Json<serde_json::Value> {
    let result = "Usage: POST with target parameter".to_string();
    Json(serde_json::json!({ "result": result }))
}

async fn skills_write_approval_endpoint(
    State(_state): State<GatewayState>,
    Json(payload): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let enabled = payload.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
    let result = persist_skills_write_approval(enabled);
    Json(serde_json::json!({ "result": result.is_ok(), "error": result.err().map(|e| e) }))
}

async fn memory_write_approval_endpoint(
    State(_state): State<GatewayState>,
    Json(payload): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let enabled = payload.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
    let result = persist_memory_write_approval(enabled);
    Json(serde_json::json!({ "result": result.is_ok(), "error": result.err().map(|e| e) }))
}

async fn approvals_mode_endpoint(
    State(_state): State<GatewayState>,
    Json(payload): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let mode = payload.get("mode").and_then(|v| v.as_str()).unwrap_or("auto");
    let mode = match mode {
        "auto" => lingshu_security::approval::ApprovalMode::Smart,
        "manual" => lingshu_security::approval::ApprovalMode::Manual,
        _ => lingshu_security::approval::ApprovalMode::Smart,
    };
    let result = persist_approvals_mode(mode);
    Json(serde_json::json!({ "result": result.is_ok(), "error": result.err().map(|e| e) }))
}

async fn skills_inline_shell_endpoint(
    State(_state): State<GatewayState>,
    Json(payload): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let enabled = payload.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
    let result = persist_skills_inline_shell(enabled);
    Json(serde_json::json!({ "result": result.is_ok(), "error": result.err().map(|e| e) }))
}