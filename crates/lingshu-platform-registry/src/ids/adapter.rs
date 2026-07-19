use async_trait::async_trait;
use lingshu_types::Platform;
use std::collections::BTreeMap;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ChatType {
    #[default]
    Dm,
    Group,
    Channel,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum MessageAttachmentKind {
    Image,
    Video,
    Audio,
    Voice,
    Document,
    Sticker,
    #[default]
    Other,
}

impl MessageAttachmentKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Voice => "voice",
            Self::Document => "document",
            Self::Sticker => "sticker",
            Self::Other => "attachment",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageAttachment {
    pub kind: MessageAttachmentKind,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub url: Option<String>,
    pub local_path: Option<String>,
    pub size_bytes: Option<u64>,
}

impl MessageAttachment {
    pub fn display_source(&self) -> Option<&str> {
        self.local_path
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .or_else(|| self.url.as_deref().filter(|value| !value.trim().is_empty()))
    }

    pub fn vision_source(&self) -> Option<&str> {
        self.local_path
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                self.url.as_deref().filter(|value| {
                    let trimmed = value.trim();
                    !trimmed.is_empty()
                        && (trimmed.starts_with("http://") || trimmed.starts_with("https://"))
                })
            })
    }
}

#[derive(Debug, Clone, Default)]
pub struct IncomingMessage {
    pub platform: Platform,
    pub user_id: String,
    pub channel_id: Option<String>,
    pub chat_type: ChatType,
    pub text: String,
    pub thread_id: Option<String>,
    pub metadata: MessageMetadata,
}

impl IncomingMessage {
    pub fn is_command(&self) -> bool {
        self.text.trim_start().starts_with('/')
    }

    pub fn get_command(&self) -> Option<&str> {
        if !self.is_command() {
            return None;
        }
        let trimmed = self.text.trim_start().trim_start_matches('/');
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let end = trimmed[..end].find('@').map_or(end, |pos| pos);
        Some(trimmed[..end].to_lowercase().leak())
    }

    pub fn get_command_args(&self) -> &str {
        if !self.is_command() {
            return &self.text;
        }
        let trimmed = self.text.trim_start();
        let after_slash = trimmed.trim_start_matches('/');
        let word_end = after_slash
            .find(char::is_whitespace)
            .unwrap_or(after_slash.len());
        after_slash[word_end..].trim_start()
    }
}

#[derive(Debug, Clone)]
pub struct OutgoingMessage {
    pub text: String,
    pub metadata: MessageMetadata,
}

#[derive(Debug, Clone, Default)]
pub struct MessageMetadata {
    pub message_id: Option<String>,
    pub channel_id: Option<String>,
    pub thread_id: Option<String>,
    pub user_display_name: Option<String>,
    pub attachments: Vec<MessageAttachment>,
    pub webhook_delivery: Option<WebhookDelivery>,
    pub preloaded_skills: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WebhookDelivery {
    pub deliver: String,
    pub deliver_extra: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTarget {
    pub channel_id: String,
    pub thread_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ClarifyPrompt {
    pub interaction_id: u64,
    pub question: String,
    pub choices: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryExperience {
    LiveEdits,
    FinalMessage,
    FullMessage,
    SingleText,
    ClientControlled,
    WebCallback,
}

impl DeliveryExperience {
    pub fn label(&self) -> &'static str {
        match self {
            Self::LiveEdits => "live edits",
            Self::FinalMessage => "final-message delivery",
            Self::FullMessage => "full-message delivery",
            Self::SingleText => "single text delivery",
            Self::ClientControlled => "client-controlled delivery",
            Self::WebCallback => "web callback delivery",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PlatformDescriptor {
    pub platform: Platform,
    pub id: &'static str,
    pub name: &'static str,
    pub emoji: &'static str,
    pub delivery_experience: DeliveryExperience,
    pub attachments: &'static str,
    pub routing: &'static str,
    pub max_chars: usize,
    pub supports_allowlist: bool,
    pub supports_home_channel: bool,
}

impl PlatformDescriptor {
    pub fn delivery_line(&self) -> String {
        format!(
            "{} | {} | {} | {} chars max",
            self.delivery_experience.label(),
            self.attachments,
            self.routing,
            self.max_chars
        )
    }
}

#[async_trait]
pub trait PlatformAdapter: Send + Sync + 'static {
    fn platform(&self) -> Platform;

    fn descriptor(&self) -> &'static PlatformDescriptor {
        PlatformRegistry::get_by_platform(self.platform())
            .expect("platform descriptor must be registered")
    }

    fn env_prefix(&self) -> Option<&'static str> {
        platform_env_prefix(self.platform())
    }

    fn parse_target(&self, target: &str) -> Option<ResolvedTarget> {
        parse_numeric_thread_target(target)
    }

    async fn start(&self, tx: mpsc::Sender<IncomingMessage>) -> anyhow::Result<()>;

    async fn send(&self, msg: OutgoingMessage) -> anyhow::Result<()>;

    fn format_response(&self, text: &str, metadata: &MessageMetadata) -> String;

    fn max_message_length(&self) -> usize;

    fn supports_markdown(&self) -> bool;

    fn supports_images(&self) -> bool;

    fn supports_files(&self) -> bool;

    fn supports_editing(&self) -> bool {
        false
    }

    async fn edit_message(
        &self,
        message_id: &str,
        metadata: &MessageMetadata,
        new_text: &str,
    ) -> anyhow::Result<String> {
        let _ = (message_id, metadata, new_text);
        anyhow::bail!("edit_message not supported by {:?}", self.platform())
    }

    async fn send_status(&self, text: &str, metadata: &MessageMetadata) -> anyhow::Result<()> {
        self.send(OutgoingMessage {
            text: text.to_string(),
            metadata: metadata.clone(),
        })
        .await
    }

    async fn send_clarify(
        &self,
        prompt: &ClarifyPrompt,
        metadata: &MessageMetadata,
    ) -> anyhow::Result<bool> {
        let _ = (prompt, metadata);
        Ok(false)
    }

    async fn send_typing(&self, metadata: &MessageMetadata) -> anyhow::Result<()> {
        let _ = metadata;
        Ok(())
    }

    async fn send_and_get_id(&self, msg: OutgoingMessage) -> anyhow::Result<Option<String>> {
        self.send(msg).await?;
        Ok(None)
    }

    async fn send_photo(
        &self,
        path: &str,
        caption: Option<&str>,
        metadata: &MessageMetadata,
    ) -> anyhow::Result<()> {
        let text = match caption {
            Some(c) => format!("[Image: {}]\n{}", path, c),
            None => format!("[Image: {}]", path),
        };
        self.send(OutgoingMessage {
            text,
            metadata: metadata.clone(),
        })
        .await
    }

    async fn send_document(
        &self,
        path: &str,
        caption: Option<&str>,
        metadata: &MessageMetadata,
    ) -> anyhow::Result<()> {
        let text = match caption {
            Some(c) => format!("[File: {}]\n{}", path, c),
            None => format!("[File: {}]", path),
        };
        self.send(OutgoingMessage {
            text,
            metadata: metadata.clone(),
        })
        .await
    }

    async fn send_voice(
        &self,
        path: &str,
        caption: Option<&str>,
        metadata: &MessageMetadata,
    ) -> anyhow::Result<()> {
        self.send_document(path, caption, metadata).await
    }

    async fn create_handoff_thread(
        &self,
        parent_chat_id: &str,
        name: &str,
    ) -> anyhow::Result<Option<String>> {
        let _ = (parent_chat_id, name);
        Ok(None)
    }
}

pub fn platform_env_prefix(platform: Platform) -> Option<&'static str> {
    match platform {
        Platform::Email => Some("EMAIL"),
        Platform::DingTalk => Some("DINGTALK"),
        Platform::Feishu => Some("FEISHU"),
        Platform::Wecom => Some("WECOM"),
        Platform::HomeAssistant => Some("HA"),
        Platform::Weixin => Some("WEIXIN"),
        Platform::Webhook | Platform::Api | Platform::Cli | Platform::Acp | Platform::Cron => None,
    }
}

pub fn is_numeric_id(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut chars = trimmed.chars();
    if let Some(first) = chars.next()
        && (first == '-' || first == '+')
    {
        return chars.next().is_some() && chars.all(|c| c.is_ascii_digit());
    }
    trimmed.chars().all(|c| c.is_ascii_digit())
}

pub fn parse_numeric_thread_target(target: &str) -> Option<ResolvedTarget> {
    if let Some((chat_id, thread_id)) = target.split_once(':')
        && is_numeric_id(chat_id)
        && thread_id.chars().all(|c| c.is_ascii_digit())
    {
        return Some(ResolvedTarget {
            channel_id: chat_id.to_string(),
            thread_id: Some(thread_id.to_string()),
        });
    }
    if is_numeric_id(target) {
        return Some(ResolvedTarget {
            channel_id: target.to_string(),
            thread_id: None,
        });
    }
    None
}

use std::sync::{OnceLock, RwLock};

pub struct PlatformRegistry;

static PLATFORM_REGISTRY: OnceLock<RwLock<BTreeMap<&'static str, &'static PlatformDescriptor>>> =
    OnceLock::new();

impl PlatformRegistry {
    fn registry() -> &'static RwLock<BTreeMap<&'static str, &'static PlatformDescriptor>> {
        PLATFORM_REGISTRY.get_or_init(|| RwLock::new(BTreeMap::new()))
    }

    pub fn register(descriptor: &'static PlatformDescriptor) {
        let registry = Self::registry();
        let mut map = registry.write().expect("platform registry lock poisoned");
        map.insert(descriptor.id, descriptor);
    }

    pub fn get(id: &str) -> Option<&'static PlatformDescriptor> {
        let registry = Self::registry();
        let map = registry.read().expect("platform registry lock poisoned");
        map.get(id).copied()
    }

    pub fn get_by_platform(platform: Platform) -> Option<&'static PlatformDescriptor> {
        let registry = Self::registry();
        let map = registry.read().expect("platform registry lock poisoned");
        map.values().find(|d| d.platform == platform).copied()
    }

    pub fn emoji(id: &str) -> &'static str {
        Self::get(id).map(|d| d.emoji).unwrap_or("✉")
    }

    pub fn supports_allowlist(id: &str) -> bool {
        Self::get(id).map(|d| d.supports_allowlist).unwrap_or(false)
    }

    pub fn supports_home_channel(id: &str) -> bool {
        Self::get(id).map(|d| d.supports_home_channel).unwrap_or(false)
    }

    pub fn all() -> Vec<&'static PlatformDescriptor> {
        let registry = Self::registry();
        let map = registry.read().expect("platform registry lock poisoned");
        map.values().copied().collect()
    }

    pub fn delivery_line(id: &str) -> String {
        if let Some(d) = Self::get(id) {
            d.delivery_line()
        } else {
            "final-message delivery | text only | platform-native routes | 4000 chars max".to_string()
        }
    }
}