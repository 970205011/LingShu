//! # Platform Adapter IDS
//!
//! PlatformAdapter trait and PlatformRegistry for platform management.

use async_trait::async_trait;
use lingshu_types::Platform;
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::{OnceLock, RwLock};
use tokio::sync::mpsc;

pub use crate::platform::platform_env_prefix;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ChatType {
    #[default]
    Dm,
    Group,
    Channel,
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

pub(crate) fn parse_numeric_thread_target(target: &str) -> Option<ResolvedTarget> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^(\d+)(?:\.(\d+))?$").expect("invalid regex"));
    if let Some(captures) = re.captures(target) {
        let channel_id = captures[1].to_string();
        let thread_id = captures.get(2).map(|m| m.as_str().to_string());
        Some(ResolvedTarget { channel_id, thread_id })
    } else {
        None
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
        _message_id: &str,
        _metadata: &MessageMetadata,
        _new_text: &str,
    ) -> anyhow::Result<String> {
        Err(anyhow::anyhow!("editing not supported"))
    }

    fn supports_reactions(&self) -> bool {
        false
    }

    async fn send_reaction(
        &self,
        _target: &str,
        _message_id: &str,
        _reaction: &str,
    ) -> anyhow::Result<()> {
        Err(anyhow::anyhow!("reactions not supported"))
    }

    fn supports_threads(&self) -> bool {
        false
    }

    fn supports_read_receipts(&self) -> bool {
        false
    }

    fn supports_message_links(&self) -> bool {
        false
    }

    fn supports_mentions(&self) -> bool {
        false
    }

    fn supports_voice(&self) -> bool {
        false
    }

    fn supports_location(&self) -> bool {
        false
    }

    fn supports_status(&self) -> bool {
        false
    }

    async fn set_status(&self, _status: &str) -> anyhow::Result<()> {
        Err(anyhow::anyhow!("status not supported"))
    }

    fn supports_presence(&self) -> bool {
        false
    }

    fn supports_typing(&self) -> bool {
        false
    }

    async fn send_typing(&self, _target: &str) -> anyhow::Result<()> {
        Err(anyhow::anyhow!("typing not supported"))
    }
}

pub use crate::platform::{IncomingMessage, MessageAttachment, MessageAttachmentKind, MessageMetadata, OutgoingMessage, ResolvedTarget};
