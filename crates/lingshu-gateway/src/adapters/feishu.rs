use std::collections::{HashMap, HashSet};
use std::env;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock as StdRwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use larksuite_oapi_sdk_rs::{Client, EventDispatcher};
use lingshu_core::lingshu_home;
use lingshu_types::Platform;
use serde_json::{Value, json};
use tokio::sync::{Mutex, RwLock, mpsc};

use crate::delivery::split_message;
use crate::platform::{
    IncomingMessage, MessageAttachment, MessageAttachmentKind, MessageMetadata, OutgoingMessage,
    PlatformAdapter,
};

const DEFAULT_BASE_URL: &str = "https://open.feishu.cn";
const MAX_MESSAGE_LENGTH: usize = 8000;
const DEDUP_TTL: Duration = Duration::from_secs(60 * 60 * 24);
const FEISHU_DEDUP_CACHE_SIZE: usize = 2048;
const TOKEN_REFRESH_SKEW: Duration = Duration::from_secs(60);
const FEISHU_REPLY_FALLBACK_CODES: [i64; 2] = [230011, 231003];
const FEISHU_CARD_ACTION_DEDUP_TTL: Duration = Duration::from_secs(15 * 60);
const FALLBACK_POST_TEXT: &str = "[Post]";
const FALLBACK_IMAGE_TEXT: &str = "[Image]";
const FALLBACK_ATTACHMENT_TEXT: &str = "[Attachment]";
const FALLBACK_FORWARD_TEXT: &str = "[Forwarded messages]";
const FALLBACK_SHARE_CHAT_TEXT: &str = "[Shared chat]";
const FALLBACK_INTERACTIVE_TEXT: &str = "[Interactive card]";

#[derive(Clone)]
pub struct FeishuAdapter {
    app_id: String,
    app_secret: String,
    base_url: String,
    verification_token: Option<String>,
    encrypt_key: Option<String>,
    allowed_users: Arc<HashSet<String>>,
    seen_event_ids: Arc<Mutex<HashMap<String, Instant>>>,
    dedup_state_path: Option<PathBuf>,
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

        let dedup_state_path = lingshu_home().join("feishu_seen_event_ids.json");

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
            seen_event_ids: Arc::new(Mutex::new(load_seen_event_ids(&dedup_state_path))),
            dedup_state_path: Some(dedup_state_path),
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

    async fn is_duplicate_event(&self, event_id: &str) -> bool {
        let mut seen = self.seen_event_ids.lock().await;
        if let Some(&expiry) = seen.get(event_id) {
            if expiry > Instant::now() {
                return true;
            }
        }
        if seen.len() >= FEISHU_DEDUP_CACHE_SIZE {
            seen.retain(|_, &mut expiry| expiry > Instant::now());
        }
        seen.insert(event_id.to_string(), Instant::now() + DEDUP_TTL);
        if let Some(path) = &self.dedup_state_path {
            if let Err(e) = save_seen_event_ids(path, &seen) {
                tracing::warn!(error = %e, "failed to save seen event ids");
            }
        }
        false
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

fn parse_csv_set(env_var: &str) -> HashSet<String> {
    env::var(env_var)
        .ok()
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn load_seen_event_ids(path: &Path) -> HashMap<String, Instant> {
    if !path.exists() {
        return HashMap::new();
    }
    match std::fs::read_to_string(path) {
        Ok(content) => {
            match serde_json::from_str::<Vec<(String, u64)>>(&content) {
                Ok(entries) => entries
                    .into_iter()
                    .filter_map(|(id, ts)| {
                        let instant = SystemTime::UNIX_EPOCH + Duration::from_millis(ts);
                        instant.duration_since(UNIX_EPOCH).ok().map(|d| (id, Instant::now() + d))
                    })
                    .filter(|(_, ts)| ts > &Instant::now())
                    .collect(),
                Err(_) => HashMap::new(),
            }
        }
        Err(_) => HashMap::new(),
    }
}

fn save_seen_event_ids(path: &Path, ids: &HashMap<String, Instant>) -> anyhow::Result<()> {
    let now = Instant::now();
    let entries: Vec<(String, u64)> = ids
        .iter()
        .filter(|&(_, ts)| ts > &now)
        .map(|(id, &ts)| {
            let duration = ts.duration_since(now);
            (id.clone(), duration.as_millis() as u64)
        })
        .collect();
    let json = serde_json::to_string(&entries)?;
    std::fs::write(path, json)?;
    Ok(())
}

async fn parse_webhook_event(
    adapter: &FeishuAdapter,
    payload: &Value,
) -> anyhow::Result<Option<IncomingMessage>> {
    let event_type = payload
        .get("header")
        .and_then(|value| value.get("event_type"))
        .and_then(Value::as_str)
        .unwrap_or("im.message.receive_v1");

    match event_type {
        "im.message.receive_v1" => parse_event(adapter, payload).await,
        "im.message.reaction.created_v1" => parse_reaction_event(adapter, payload, true).await,
        "im.message.reaction.deleted_v1" => parse_reaction_event(adapter, payload, false).await,
        "card.action.trigger" => parse_card_action_event(adapter, payload).await,
        _ => Ok(None),
    }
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
        crate::platform::ChatType::Dm
    } else {
        crate::platform::ChatType::Group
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
        chat_type: crate::platform::ChatType::Group,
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
        chat_type: crate::platform::ChatType::Group,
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
