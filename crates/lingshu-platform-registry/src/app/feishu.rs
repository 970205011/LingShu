use std::collections::{HashMap, HashSet};
use std::env;
use std::sync::{Arc, RwLock as StdRwLock};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use larksuite_oapi_sdk_rs::{Client, EventDispatcher};
use lingshu_types::Platform;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::{Mutex, RwLock, mpsc};

use crate::ids::adapter::{
    ChatType, IncomingMessage, MessageAttachment, MessageAttachmentKind, MessageMetadata,
    OutgoingMessage, PlatformAdapter, PlatformDescriptor, ResolvedTarget,
};
use crate::ids::common::{PlatformCapabilities, PlatformType, RegistrationResult, UserInfo};
use crate::ids::registrar::PlatformRegistrar;

const DEFAULT_BASE_URL: &str = "https://open.feishu.cn";
const MAX_MESSAGE_LENGTH: usize = 8000;
const TOKEN_REFRESH_SKEW: Duration = Duration::from_secs(60);
const FEISHU_REPLY_FALLBACK_CODES: [i64; 2] = [230011, 231003];
const FEISHU_CARD_ACTION_DEDUP_TTL: Duration = Duration::from_secs(15 * 60);
const FALLBACK_POST_TEXT: &str = "[Post]";
const FALLBACK_IMAGE_TEXT: &str = "[Image]";
const FALLBACK_ATTACHMENT_TEXT: &str = "[Attachment]";
const FALLBACK_FORWARD_TEXT: &str = "[Forwarded messages]";
const FALLBACK_SHARE_CHAT_TEXT: &str = "[Shared chat]";
const FALLBACK_INTERACTIVE_TEXT: &str = "[Interactive card]";

pub static FEISHU_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::Feishu,
    id: "feishu",
    name: "Feishu",
    emoji: "📧",
    delivery_experience: crate::ids::adapter::DeliveryExperience::FinalMessage,
    attachments: "images, documents",
    routing: "chat_id",
    max_chars: MAX_MESSAGE_LENGTH,
    supports_allowlist: true,
    supports_home_channel: true,
};

#[derive(Clone)]
pub struct FeishuAdapter {
    app_id: String,
    app_secret: String,
    base_url: String,
    verification_token: Option<String>,
    encrypt_key: Option<String>,
    allowed_users: Arc<HashSet<String>>,
    card_action_tokens: Arc<Mutex<HashMap<String, Instant>>>,
    tenant_token: Arc<RwLock<Option<CachedToken>>>,
    bot_name: Arc<StdRwLock<Option<String>>>,
    bot_identity_lookup_attempted: Arc<Mutex<bool>>,
    http: reqwest::Client,
}

struct CachedToken {
    token: String,
    expires_at: Instant,
}

impl FeishuAdapter {
    pub fn from_env() -> Option<Self> {
        let app_id = env::var("FEISHU_APP_ID").ok()?.trim().to_string();
        let app_secret = env::var("FEISHU_APP_SECRET").ok()?.trim().to_string();
        if app_id.is_empty() || app_secret.is_empty() {
            return None;
        }

        Some(Self {
            app_id,
            app_secret,
            base_url: env::var("FEISHU_BASE_URL")
                .unwrap_or_else(|_| DEFAULT_BASE_URL.to_string())
                .trim_end_matches('/')
                .to_string(),
            verification_token: env::var("FEISHU_VERIFICATION_TOKEN")
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
            encrypt_key: env::var("FEISHU_ENCRYPT_KEY")
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
            allowed_users: Arc::new(parse_csv_set("FEISHU_ALLOWED_USERS")),
            card_action_tokens: Arc::new(Mutex::new(HashMap::new())),
            tenant_token: Arc::new(RwLock::new(None)),
            bot_name: Arc::new(StdRwLock::new(None)),
            bot_identity_lookup_attempted: Arc::new(Mutex::new(false)),
            http: reqwest::Client::new(),
        })
    }

    pub fn is_available() -> bool {
        env::var("FEISHU_APP_ID").is_ok() && env::var("FEISHU_APP_SECRET").is_ok()
    }

    async fn ensure_bot_identity(&self) {
        if env::var("FEISHU_BOT_OPEN_ID")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .is_some()
            || env::var("FEISHU_BOT_USER_ID")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .is_some()
            || env::var("FEISHU_BOT_NAME")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .is_some()
            || self
                .bot_name
                .read()
                .map(|name| name.is_some())
                .unwrap_or(false)
        {
            return;
        }
        let mut attempted = self.bot_identity_lookup_attempted.lock().await;
        if *attempted {
            return;
        }
        *attempted = true;
        drop(attempted);

        let token = match self.get_tenant_token().await {
            Ok(token) => token,
            Err(e) => {
                tracing::warn!(error = %e, "failed to get tenant token for bot identity");
                return;
            }
        };

        let url = format!("{}/open-apis/im/v1/bots/me", self.base_url);
        let resp = self
            .http
            .get(&url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await;

        match resp {
            Ok(resp) => {
                if resp.status().is_success() {
                    if let Ok(json) = resp.json::<Value>().await {
                        if let Some(bot) = json.get("data") {
                            if let Some(name) = bot.get("bot_name").and_then(Value::as_str) {
                                *self.bot_name.write().unwrap() = Some(name.to_string());
                                tracing::info!(name = %name, "feishu bot identity resolved");
                            }
                        }
                    }
                } else {
                    tracing::warn!(status = %resp.status(), "failed to resolve bot identity");
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "failed to resolve bot identity");
            }
        }
    }

    async fn get_tenant_token(&self) -> anyhow::Result<String> {
        let now = Instant::now();
        {
            let token = self.tenant_token.read().await;
            if let Some(token) = token.as_ref() {
                if token.expires_at > now + TOKEN_REFRESH_SKEW {
                    return Ok(token.token.clone());
                }
            }
        }

        let url = format!("{}/open-apis/auth/v3/tenant_access_token/internal", self.base_url);
        let resp = self
            .http
            .post(&url)
            .json(&json!({
                "app_id": self.app_id,
                "app_secret": self.app_secret,
            }))
            .send()
            .await?;

        let body: Value = resp.json().await?;
        let code = body.get("code").and_then(Value::as_i64).unwrap_or(-1);
        if code != 0 {
            let msg = body.get("msg").and_then(Value::as_str).unwrap_or("unknown");
            return Err(anyhow::anyhow!("tenant token request failed: code={}, msg={}", code, msg));
        }

        let token = body
            .get("tenant_access_token")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("tenant_access_token not found"))?;
        let expires_in = body
            .get("expire")
            .and_then(Value::as_i64)
            .unwrap_or(7200);

        *self.tenant_token.write().await = Some(CachedToken {
            token: token.to_string(),
            expires_at: now + Duration::from_secs(expires_in as u64),
        });

        Ok(token.to_string())
    }

    async fn send_formatted_chunks(
        &self,
        receive_id: &str,
        chunks: Vec<String>,
        metadata: &MessageMetadata,
    ) -> anyhow::Result<Option<String>> {
        let token = self.get_tenant_token().await?;
        let mut last_message_id: Option<String> = None;

        for (idx, chunk) in chunks.iter().enumerate() {
            let is_last = idx == chunks.len() - 1;
            let url = format!("{}/open-apis/im/v1/messages?receive_id_type=chat_id", self.base_url);
            let content_json = json!({ "text": chunk }).to_string();
            let mut payload = json!({
                "receive_id": receive_id,
                "msg_type": "text",
                "content": content_json,
            });

            if let Some(thread_id) = &metadata.thread_id {
                payload["thread_id"] = thread_id.clone().into();
            }

            if !is_last {
                payload["reply_in_thread"] = false.into();
            }

            let resp = self
                .http
                .post(&url)
                .header("Authorization", format!("Bearer {}", token))
                .header("Content-Type", "application/json")
                .json(&payload)
                .send()
                .await?;

            let body: Value = resp.json().await?;
            let code = body.get("code").and_then(Value::as_i64).unwrap_or(-1);
            if code != 0 {
                let msg = body.get("msg").and_then(Value::as_str).unwrap_or("unknown");
                if FEISHU_REPLY_FALLBACK_CODES.contains(&code) && !is_last {
                    continue;
                }
                return Err(anyhow::anyhow!("send message failed: code={}, msg={}", code, msg));
            }

            if is_last {
                last_message_id = body
                    .get("data")
                    .and_then(|data| data.get("message_id"))
                    .and_then(Value::as_str)
                    .map(str::to_string);
            }
        }

        Ok(last_message_id)
    }

    async fn enrich_incoming_resources(&self, message_id: &str, normalized: &mut NormalizedMessage) {
        let token = match self.get_tenant_token().await {
            Ok(t) => t,
            Err(e) => {
                tracing::warn!(error = %e, "failed to get tenant token for resource enrichment");
                return;
            }
        };

        let url = format!("{}/open-apis/im/v1/messages/{}", self.base_url, message_id);
        let resp = self
            .http
            .get(&url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await;

        match resp {
            Ok(resp) => {
                if resp.status().is_success() {
                    if let Ok(json) = resp.json::<Value>().await {
                        if let Some(data) = json.get("data") {
                            if let Some(message) = data.get("message") {
                                if let Some(resources) = message.get("resources").and_then(Value::as_array) {
                                    for resource in resources {
                                        if let Some(file_token) = resource.get("file_token").and_then(Value::as_str) {
                                            if let Some(name) = resource.get("name").and_then(Value::as_str) {
                                                normalized.resources.push((file_token.to_string(), name.to_string()));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "failed to enrich incoming resources");
            }
        }
    }
}

#[async_trait]
impl PlatformAdapter for FeishuAdapter {
    fn platform(&self) -> Platform {
        Platform::Feishu
    }

    fn descriptor(&self) -> &'static PlatformDescriptor {
        &FEISHU_DESCRIPTOR
    }

    fn env_prefix(&self) -> Option<&'static str> {
        Some("FEISHU")
    }

    fn parse_target(&self, target: &str) -> Option<ResolvedTarget> {
        if let Some((chat_id, thread_id)) = target.split_once(':') {
            return Some(ResolvedTarget {
                channel_id: chat_id.to_string(),
                thread_id: Some(thread_id.to_string()),
            });
        }
        Some(ResolvedTarget {
            channel_id: target.to_string(),
            thread_id: None,
        })
    }

    async fn start(&self, tx: mpsc::Sender<IncomingMessage>) -> anyhow::Result<()> {
        self.ensure_bot_identity().await;

        tracing::info!("Feishu adapter starting WebSocket connection...");

        let client = Client::builder(&self.app_id, &self.app_secret)
            .base_url(self.base_url.clone())
            .build()?;

        let adapter1 = self.clone();
        let adapter2 = self.clone();
        let adapter3 = self.clone();
        let adapter4 = self.clone();
        let tx1 = tx.clone();
        let tx2 = tx.clone();
        let tx3 = tx.clone();
        let tx4 = tx.clone();

        let dispatcher = EventDispatcher::new(
            self.verification_token.clone().unwrap_or_default(),
            self.encrypt_key.clone().unwrap_or_default(),
        )
        .on_event("im.message.receive_v1", move |event| {
            let adapter = adapter1.clone();
            let tx = tx1.clone();
            async move {
                tracing::info!(event_type = "im.message.receive_v1", "Received Feishu WebSocket event");
                tracing::debug!(event_data = %event.to_string().get(0..500).unwrap_or(""), "Raw event data");

                match parse_event(&adapter, &event).await {
                    Ok(Some(message)) => {
                        tracing::info!(text_len = message.text.len(), "Parsed Feishu message, sending to channel");
                        let _ = tx.send(message).await;
                    }
                    Ok(None) => {
                        tracing::info!("parse_event returned None - message filtered");
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "Failed to parse Feishu event");
                    }
                }
                Ok(())
            }
        })
        .on_event("im.message.reaction.created_v1", move |event| {
            let adapter = adapter2.clone();
            let tx = tx2.clone();
            async move {
                match parse_reaction_event(&adapter, &event, true).await {
                    Ok(Some(message)) => {
                        let _ = tx.send(message).await;
                    }
                    _ => {}
                }
                Ok(())
            }
        })
        .on_event("im.message.reaction.deleted_v1", move |event| {
            let adapter = adapter3.clone();
            let tx = tx3.clone();
            async move {
                match parse_reaction_event(&adapter, &event, false).await {
                    Ok(Some(message)) => {
                        let _ = tx.send(message).await;
                    }
                    _ => {}
                }
                Ok(())
            }
        })
        .on_event("card.action.trigger", move |event| {
            let adapter = adapter4.clone();
            let tx = tx4.clone();
            async move {
                match parse_card_action_event(&adapter, &event).await {
                    Ok(Some(message)) => {
                        let _ = tx.send(message).await;
                    }
                    _ => {}
                }
                Ok(())
            }
        });

        tracing::info!("Feishu WebSocket client starting...");

        client
            .ws_client(dispatcher)
            .start()
            .await?;

        tracing::info!("Feishu WebSocket connection closed");

        Ok(())
    }

    async fn send(&self, msg: OutgoingMessage) -> anyhow::Result<()> {
        let receive_id = msg
            .metadata
            .channel_id
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("Feishu delivery requires channel_id"))?;
        let formatted = self.format_response(&msg.text, &msg.metadata);
        let chunks = split_message(&formatted, MAX_MESSAGE_LENGTH);
        let _ = self
            .send_formatted_chunks(receive_id, chunks, &msg.metadata)
            .await?;
        Ok(())
    }

    async fn send_and_get_id(&self, msg: OutgoingMessage) -> anyhow::Result<Option<String>> {
        let receive_id = msg
            .metadata
            .channel_id
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("Feishu delivery requires channel_id"))?;
        let formatted = self.format_response(&msg.text, &msg.metadata);
        let chunks = split_message(&formatted, MAX_MESSAGE_LENGTH);
        self.send_formatted_chunks(receive_id, chunks, &msg.metadata)
            .await
    }

    fn format_response(&self, text: &str, _metadata: &MessageMetadata) -> String {
        text.to_string()
    }

    fn max_message_length(&self) -> usize {
        MAX_MESSAGE_LENGTH
    }

    fn supports_markdown(&self) -> bool {
        true
    }

    fn supports_images(&self) -> bool {
        true
    }

    fn supports_files(&self) -> bool {
        true
    }
}

fn split_message(text: &str, max_length: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();

    for line in text.lines() {
        if current.is_empty() {
            current.push_str(line);
        } else if current.len() + line.len() + 1 <= max_length {
            current.push('\n');
            current.push_str(line);
        } else {
            chunks.push(current);
            current = line.to_string();
        }
    }

    if !current.is_empty() {
        chunks.push(current);
    }

    chunks
}

fn parse_csv_set(env_var: &str) -> HashSet<String> {
    env::var(env_var)
        .ok()
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

async fn parse_event(
    adapter: &FeishuAdapter,
    payload: &Value,
) -> anyhow::Result<Option<IncomingMessage>> {
    let event = payload.get("event").unwrap_or(payload);
    let message = event
        .get("message")
        .ok_or_else(|| anyhow::anyhow!("Feishu event missing message payload"))?;

    let user_id = event
        .get("sender")
        .and_then(|value| value.get("sender_id"))
        .and_then(|value| {
            value
                .get("open_id")
                .or_else(|| value.get("user_id"))
                .or_else(|| value.get("union_id"))
        })
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();

    if user_id.is_empty() {
        return Ok(None);
    }
    if !adapter.allowed_users.is_empty() && !adapter.allowed_users.contains(&user_id) {
        return Ok(None);
    }

    let chat_id = message
        .get("chat_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if chat_id.is_empty() {
        return Ok(None);
    }

    let message_id = message
        .get("message_id")
        .and_then(Value::as_str)
        .map(str::to_string);
    let message_type = message
        .get("message_type")
        .and_then(Value::as_str)
        .unwrap_or("text");
    let raw_content = message.get("content").and_then(Value::as_str).unwrap_or("");
    let mut normalized = normalize_message_content(message_type, raw_content);
    if !should_accept_feishu_message(event, message, raw_content, &normalized) {
        return Ok(None);
    }

    if let Some(message_id) = message_id.as_deref()
        && !normalized.resources.is_empty()
    {
        adapter
            .enrich_incoming_resources(message_id, &mut normalized)
            .await;
    }

    let thread_id = message
        .get("thread_id")
        .and_then(Value::as_str)
        .map(str::to_string);
    let text = render_feishu_incoming_text(&normalized.text, &normalized.attachments);
    if text.trim().is_empty() {
        return Ok(None);
    }

    let feishu_chat_type = message
        .get("chat_type")
        .and_then(Value::as_str)
        .unwrap_or("p2p");
    let chat_type = if feishu_chat_type.eq_ignore_ascii_case("p2p") {
        ChatType::Dm
    } else {
        ChatType::Group
    };

    Ok(Some(IncomingMessage {
        platform: Platform::Feishu,
        user_id,
        channel_id: Some(chat_id.clone()),
        chat_type,
        text,
        thread_id: thread_id.clone(),
        metadata: MessageMetadata {
            message_id,
            channel_id: Some(chat_id),
            thread_id,
            user_display_name: event
                .get("sender")
                .and_then(|value| value.get("sender_id"))
                .and_then(|value| value.get("open_id"))
                .and_then(Value::as_str)
                .map(str::to_string),
            attachments: normalized.attachments,
            ..Default::default()
        },
    }))
}

async fn parse_reaction_event(
    adapter: &FeishuAdapter,
    payload: &Value,
    created: bool,
) -> anyhow::Result<Option<IncomingMessage>> {
    let event = payload.get("event").unwrap_or(payload);

    let operator_type = event
        .get("operator_type")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(operator_type.as_str(), "bot" | "app") {
        return Ok(None);
    }

    let target_message_id = event
        .get("message_id")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string);
    if target_message_id.is_none() {
        return Ok(None);
    }

    let user_id = event
        .get("operator")
        .and_then(|value| value.get("operator_id"))
        .and_then(|value| {
            value
                .get("open_id")
                .or_else(|| value.get("user_id"))
                .or_else(|| value.get("union_id"))
        })
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if user_id.is_empty() {
        return Ok(None);
    }
    if !adapter.allowed_users.is_empty() && !adapter.allowed_users.contains(&user_id) {
        return Ok(None);
    }

    let emoji = event
        .get("reaction_type")
        .and_then(Value::as_str)
        .unwrap_or("");
    if emoji.is_empty() {
        return Ok(None);
    }

    let chat_id = event
        .get("chat_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if chat_id.is_empty() {
        return Ok(None);
    }

    let text = if created {
        format!("reacted with {}", emoji)
    } else {
        format!("removed reaction {}", emoji)
    };

    Ok(Some(IncomingMessage {
        platform: Platform::Feishu,
        user_id,
        channel_id: Some(chat_id.clone()),
        chat_type: ChatType::Group,
        text,
        thread_id: None,
        metadata: MessageMetadata {
            message_id: target_message_id,
            channel_id: Some(chat_id),
            thread_id: None,
            user_display_name: None,
            attachments: Vec::new(),
            ..Default::default()
        },
    }))
}

async fn parse_card_action_event(
    adapter: &FeishuAdapter,
    payload: &Value,
) -> anyhow::Result<Option<IncomingMessage>> {
    let event = payload.get("event").unwrap_or(payload);

    let token = event
        .get("token")
        .and_then(Value::as_str)
        .unwrap_or("");
    if token.is_empty() {
        return Ok(None);
    }

    let mut card_tokens = adapter.card_action_tokens.lock().await;
    if card_tokens.contains_key(token) {
        return Ok(None);
    }
    card_tokens.insert(token.to_string(), Instant::now() + FEISHU_CARD_ACTION_DEDUP_TTL);

    let user_id = event
        .get("operator")
        .and_then(|value| value.get("operator_id"))
        .and_then(|value| {
            value
                .get("open_id")
                .or_else(|| value.get("user_id"))
                .or_else(|| value.get("union_id"))
        })
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if user_id.is_empty() {
        return Ok(None);
    }
    if !adapter.allowed_users.is_empty() && !adapter.allowed_users.contains(&user_id) {
        return Ok(None);
    }

    let chat_id = event
        .get("open_chat_id")
        .and_then(Value::as_str)
        .or_else(|| event.get("chat_id").and_then(Value::as_str))
        .unwrap_or("")
        .trim()
        .to_string();
    if chat_id.is_empty() {
        return Ok(None);
    }

    let action_value = event
        .get("action")
        .and_then(|value| value.get("value"))
        .and_then(Value::as_str)
        .unwrap_or("");

    Ok(Some(IncomingMessage {
        platform: Platform::Feishu,
        user_id,
        channel_id: Some(chat_id.clone()),
        chat_type: ChatType::Group,
        text: format!("[Card Action] {}", action_value),
        thread_id: None,
        metadata: MessageMetadata {
            message_id: None,
            channel_id: Some(chat_id),
            thread_id: None,
            user_display_name: None,
            attachments: Vec::new(),
            ..Default::default()
        },
    }))
}

struct NormalizedMessage {
    text: String,
    attachments: Vec<MessageAttachment>,
    resources: Vec<(String, String)>,
}

fn normalize_message_content(message_type: &str, raw_content: &str) -> NormalizedMessage {
    let mut result = NormalizedMessage {
        text: String::new(),
        attachments: Vec::new(),
        resources: Vec::new(),
    };

    match message_type {
        "text" => {
            if let Ok(json) = serde_json::from_str::<Value>(raw_content) {
                result.text = json.get("text").and_then(Value::as_str).unwrap_or(raw_content).to_string();
            } else {
                result.text = raw_content.to_string();
            }
        }
        "post" => {
            result.text = FALLBACK_POST_TEXT.to_string();
        }
        "image" => {
            if let Ok(json) = serde_json::from_str::<Value>(raw_content) {
                if let Some(image_key) = json.get("image_key").and_then(Value::as_str) {
                    result.attachments.push(MessageAttachment {
                        kind: MessageAttachmentKind::Image,
                        url: Some(image_key.to_string()),
                        file_name: None,
                        mime_type: None,
                        local_path: None,
                        size_bytes: None,
                    });
                }
            }
            result.text = FALLBACK_IMAGE_TEXT.to_string();
        }
        "file" => {
            if let Ok(json) = serde_json::from_str::<Value>(raw_content) {
                if let Some(file_token) = json.get("file_token").and_then(Value::as_str) {
                    let name = json.get("name").and_then(Value::as_str).unwrap_or("file").to_string();
                    result.attachments.push(MessageAttachment {
                        kind: MessageAttachmentKind::Document,
                        url: Some(file_token.to_string()),
                        file_name: Some(name),
                        mime_type: None,
                        local_path: None,
                        size_bytes: None,
                    });
                }
            }
            result.text = FALLBACK_ATTACHMENT_TEXT.to_string();
        }
        "interactive" => {
            result.text = FALLBACK_INTERACTIVE_TEXT.to_string();
        }
        "share_chat" => {
            result.text = FALLBACK_SHARE_CHAT_TEXT.to_string();
        }
        "forward" => {
            result.text = FALLBACK_FORWARD_TEXT.to_string();
        }
        _ => {
            result.text = raw_content.to_string();
        }
    }

    result
}

fn should_accept_feishu_message(
    event: &Value,
    message: &Value,
    _raw_content: &str,
    normalized: &NormalizedMessage,
) -> bool {
    if normalized.text.trim().is_empty() && normalized.attachments.is_empty() {
        return false;
    }

    let sender_type = event
        .get("sender")
        .and_then(|value| value.get("sender_type"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if sender_type.eq_ignore_ascii_case("app") || sender_type.eq_ignore_ascii_case("bot") {
        return false;
    }

    let message_type = message.get("message_type").and_then(Value::as_str).unwrap_or("");
    if message_type.eq_ignore_ascii_case("system") {
        return false;
    }

    true
}

fn render_feishu_incoming_text(text: &str, attachments: &[MessageAttachment]) -> String {
    let mut result = text.to_string();
    for attachment in attachments {
        match &attachment.kind {
            MessageAttachmentKind::Image => {
                if let Some(url) = &attachment.url {
                    result.push_str(&format!(" [Image: {}]", url));
                }
            }
            MessageAttachmentKind::Document => {
                let name = attachment.file_name.as_deref().unwrap_or("file");
                result.push_str(&format!(" [File: {}]", name));
            }
            _ => {}
        }
    }
    result
}

#[derive(Debug, Deserialize)]
struct BeginResponse {
    device_code: String,
    user_code: String,
    expires_in: i32,
    interval: i32,
}

#[derive(Debug, Deserialize)]
struct PollResponse {
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    error_description: Option<String>,
    #[serde(default)]
    client_id: Option<String>,
    #[serde(default)]
    client_secret: Option<String>,
    #[serde(default)]
    user_info: Option<FeishuUserInfo>,
}

#[derive(Debug, Deserialize)]
struct FeishuUserInfo {
    open_id: String,
    tenant_brand: String,
}

pub struct FeishuRegistrar {
    client: reqwest::Client,
    accounts_domain: String,
    open_domain: String,
}

impl FeishuRegistrar {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            accounts_domain: "https://accounts.feishu.cn".to_string(),
            open_domain: "https://open.feishu.cn".to_string(),
        }
    }

    async fn begin_registration(&self) -> anyhow::Result<BeginResponse> {
        let url = format!("{}/oauth/v1/app/registration", self.accounts_domain);
        let response = self
            .client
            .post(&url)
            .form(&[
                ("action", "begin"),
                ("archetype", "PersonalAgent"),
                ("auth_method", "client_secret"),
                ("request_user_info", "open_id tenant_brand"),
            ])
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("begin registration HTTP {status}: {body}");
        }

        let begin: BeginResponse = response.json().await?;
        if begin.device_code.is_empty() {
            anyhow::bail!("begin registration returned empty device_code");
        }
        Ok(begin)
    }

    async fn poll_registration(&self, device_code: &str) -> anyhow::Result<PollResponse> {
        let url = format!("{}/oauth/v1/app/registration", self.accounts_domain);
        let response = self
            .client
            .post(&url)
            .form(&[("action", "poll"), ("device_code", device_code)])
            .send()
            .await?;

        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        let poll: PollResponse = match serde_json::from_str(&text) {
            Ok(p) => p,
            Err(e) => {
                anyhow::bail!("poll registration HTTP {status} parse error: {e}; body: {text}")
            }
        };
        Ok(poll)
    }
}

#[async_trait]
impl PlatformRegistrar for FeishuRegistrar {
    fn platform_id(&self) -> &str {
        "feishu"
    }

    fn platform_name(&self) -> &str {
        "Feishu"
    }

    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities {
            platform_type: PlatformType::WebSocket,
            supports_real_time: true,
            requires_public_ip: false,
            requires_cli_install: false,
            cli_name: Some("lark-cli".to_string()),
        }
    }

    async fn register(&self) -> anyhow::Result<RegistrationResult> {
        let begin = self.begin_registration().await?;

        let qr_url = format!(
            "{}/page/cli?user_code={}&from=sdk&source=rust-sdk&tp=sdk",
            self.open_domain, begin.user_code
        );

        println!();
        println!("  📱 请使用飞书扫描以下二维码：");
        println!("  {}", qr_url);
        println!("  ⏱️ 二维码有效期 {} 秒", begin.expires_in);
        println!();
        println!("  等待扫码确认中...（按 Ctrl+C 取消）");

        let interval = std::cmp::max(begin.interval, 3) as u64;
        let max_wait = begin.expires_in as u64;
        let mut elapsed = 0u64;

        loop {
            tokio::time::sleep(Duration::from_secs(interval)).await;
            elapsed += interval;

            if elapsed >= max_wait {
                anyhow::bail!("QR code expired");
            }

            match self.poll_registration(&begin.device_code).await {
                Ok(poll) => {
                    if poll.error.is_none() {
                        if let Some(client_id) = poll.client_id {
                            if !client_id.is_empty() {
                                let client_secret = poll.client_secret.unwrap_or_default();
                                let user_info = poll.user_info.map(|u| UserInfo {
                                    open_id: u.open_id,
                                    tenant_brand: u.tenant_brand,
                                });
                                return Ok(RegistrationResult {
                                    app_id: client_id,
                                    app_secret: client_secret,
                                    extra_config: None,
                                    user_info,
                                });
                            }
                        }
                    }

                    let err = poll.error.unwrap_or_default();
                    match err.as_str() {
                        "authorization_pending" => continue,
                        "slow_down" => {
                            tokio::time::sleep(Duration::from_secs(2)).await;
                            continue;
                        }
                        "access_denied" => anyhow::bail!("用户拒绝授权"),
                        "expired_token" | "invalid_grant" => {
                            anyhow::bail!("device code 已过期，请重试")
                        }
                        other => anyhow::bail!(
                            "注册失败: {} ({})",
                            poll.error_description.unwrap_or_default(),
                            other
                        ),
                    }
                }
                Err(e) => {
                    eprintln!("  ⚠️ 轮询失败，重试中: {e}");
                    continue;
                }
            }
        }
    }
}

impl Default for FeishuRegistrar {
    fn default() -> Self {
        Self::new()
    }
}