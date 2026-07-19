use std::sync::Arc;

use async_trait::async_trait;
use lingshu_types::Platform;
use serde::Deserialize;
use tokio::sync::{Mutex, mpsc};

use crate::ids::adapter::{
    IncomingMessage, MessageMetadata, OutgoingMessage, PlatformAdapter, PlatformDescriptor,
};

const MAX_MESSAGE_LENGTH: usize = 65_536;

pub static WEBHOOK_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::Webhook,
    id: "webhook",
    name: "Webhook",
    emoji: "🔗",
    delivery_experience: crate::ids::adapter::DeliveryExperience::WebCallback,
    attachments: "none",
    routing: "channel_id",
    max_chars: MAX_MESSAGE_LENGTH,
    supports_allowlist: false,
    supports_home_channel: false,
};

pub struct WebhookAdapter {
    outbox: Arc<Mutex<Vec<OutgoingMessage>>>,
}

impl WebhookAdapter {
    pub fn new() -> Self {
        Self {
            outbox: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn from_env() -> Option<Self> {
        Some(Self::new())
    }

    pub fn is_available() -> bool {
        true
    }

    pub fn parse_incoming(payload: &WebhookPayload) -> IncomingMessage {
        IncomingMessage {
            platform: Platform::Webhook,
            user_id: payload.user_id.clone().unwrap_or_else(|| "webhook".into()),
            channel_id: payload.channel_id.clone(),
            chat_type: crate::ids::adapter::ChatType::Channel,
            text: payload.text.clone(),
            thread_id: None,
            metadata: MessageMetadata {
                message_id: payload.message_id.clone(),
                channel_id: payload.channel_id.clone(),
                ..Default::default()
            },
        }
    }

    pub async fn drain_outbox(&self) -> Vec<OutgoingMessage> {
        let mut outbox = self.outbox.lock().await;
        std::mem::take(&mut *outbox)
    }

    pub fn outbox(&self) -> Arc<Mutex<Vec<OutgoingMessage>>> {
        self.outbox.clone()
    }
}

impl Default for WebhookAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct WebhookPayload {
    pub text: String,
    pub user_id: Option<String>,
    pub channel_id: Option<String>,
    pub message_id: Option<String>,
}

#[async_trait]
impl PlatformAdapter for WebhookAdapter {
    fn platform(&self) -> Platform {
        Platform::Webhook
    }

    fn descriptor(&self) -> &'static PlatformDescriptor {
        &WEBHOOK_DESCRIPTOR
    }

    fn env_prefix(&self) -> Option<&'static str> {
        None
    }

    fn parse_target(&self, _target: &str) -> Option<crate::ids::adapter::ResolvedTarget> {
        None
    }

    async fn start(&self, _tx: mpsc::Sender<IncomingMessage>) -> anyhow::Result<()> {
        futures::future::pending::<()>().await;
        Ok(())
    }

    async fn send(&self, msg: OutgoingMessage) -> anyhow::Result<()> {
        let mut outbox = self.outbox.lock().await;
        outbox.push(msg);
        Ok(())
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
        false
    }

    fn supports_files(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_incoming_basic() {
        let payload = WebhookPayload {
            text: "hello".into(),
            user_id: Some("user1".into()),
            channel_id: None,
            message_id: None,
        };
        let msg = WebhookAdapter::parse_incoming(&payload);
        assert_eq!(msg.text, "hello");
        assert_eq!(msg.user_id, "user1");
    }

    #[test]
    fn parse_incoming_defaults() {
        let payload = WebhookPayload {
            text: "test".into(),
            user_id: None,
            channel_id: None,
            message_id: None,
        };
        let msg = WebhookAdapter::parse_incoming(&payload);
        assert_eq!(msg.user_id, "webhook");
    }

    #[tokio::test]
    async fn send_collects_in_outbox() {
        let adapter = WebhookAdapter::new();
        let msg = OutgoingMessage {
            text: "response".into(),
            metadata: MessageMetadata::default(),
        };
        adapter.send(msg).await.expect("send");

        let out = adapter.drain_outbox().await;
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].text, "response");
    }

    #[tokio::test]
    async fn drain_clears_outbox() {
        let adapter = WebhookAdapter::new();
        adapter
            .send(OutgoingMessage {
                text: "msg1".into(),
                metadata: MessageMetadata::default(),
            })
            .await
            .expect("send");

        let out1 = adapter.drain_outbox().await;
        assert_eq!(out1.len(), 1);

        let out2 = adapter.drain_outbox().await;
        assert_eq!(out2.len(), 0);
    }

    #[test]
    fn webhook_capabilities() {
        let adapter = WebhookAdapter::new();
        assert_eq!(adapter.max_message_length(), 65_536);
        assert!(adapter.supports_markdown());
        assert!(!adapter.supports_images());
    }
}

pub struct WebhookRegistrar;

impl WebhookRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl crate::ids::registrar::PlatformRegistrar for WebhookRegistrar {
    fn platform_id(&self) -> &str {
        "webhook"
    }

    fn platform_name(&self) -> &str {
        "Webhook"
    }

    fn capabilities(&self) -> crate::ids::common::PlatformCapabilities {
        crate::ids::common::PlatformCapabilities {
            platform_type: crate::ids::common::PlatformType::Webhook,
            supports_real_time: false,
            requires_public_ip: false,
            requires_cli_install: false,
            cli_name: None,
        }
    }

    async fn register(&self) -> anyhow::Result<crate::ids::common::RegistrationResult> {
        Ok(crate::ids::common::RegistrationResult {
            app_id: "".to_string(),
            app_secret: "".to_string(),
            extra_config: None,
            user_info: None,
        })
    }

    fn requires_manual_config(&self) -> bool {
        false
    }
}

impl Default for WebhookRegistrar {
    fn default() -> Self {
        Self::new()
    }
}