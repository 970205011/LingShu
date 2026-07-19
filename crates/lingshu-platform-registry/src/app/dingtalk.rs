use std::env;
use std::time::Duration;

use async_trait::async_trait;
use lingshu_types::Platform;
use serde::{Deserialize, Serialize};
use tokio::sync::{RwLock, mpsc};
use tracing::{debug, error, info};

use crate::ids::adapter::{
    IncomingMessage, MessageMetadata, OutgoingMessage, PlatformAdapter, PlatformDescriptor,
};

const MAX_MESSAGE_LENGTH: usize = 6000;
const API_BASE: &str = "https://api.dingtalk.com";

pub static DINGTALK_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::DingTalk,
    id: "dingtalk",
    name: "DingTalk",
    emoji: "💬",
    delivery_experience: crate::ids::adapter::DeliveryExperience::FinalMessage,
    attachments: "images",
    routing: "chat_id",
    max_chars: MAX_MESSAGE_LENGTH,
    supports_allowlist: false,
    supports_home_channel: false,
};

pub struct DingTalkAdapter {
    app_key: String,
    app_secret: String,
    robot_code: Option<String>,
    access_token: RwLock<String>,
}

impl DingTalkAdapter {
    pub fn from_env() -> Option<Self> {
        let app_key = env::var("DINGTALK_APP_KEY").ok()?;
        let app_secret = env::var("DINGTALK_APP_SECRET").ok()?;
        let robot_code = env::var("DINGTALK_ROBOT_CODE").ok();

        Some(Self {
            app_key,
            app_secret,
            robot_code,
            access_token: RwLock::new(String::new()),
        })
    }

    pub fn is_available() -> bool {
        env::var("DINGTALK_APP_KEY").is_ok() && env::var("DINGTALK_APP_SECRET").is_ok()
    }

    async fn refresh_token(&self) -> anyhow::Result<String> {
        let client = reqwest::Client::new();
        let body = serde_json::json!({
            "appKey": self.app_key,
            "appSecret": self.app_secret,
        });

        let resp = client
            .post(format!("{API_BASE}/v1.0/oauth2/accessToken"))
            .header("Content-Type", "application/json")
            .json(&body)
            .timeout(Duration::from_secs(15))
            .send()
            .await?;

        let json: serde_json::Value = resp.json().await?;
        let token = json["accessToken"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("No accessToken in response"))?
            .to_string();

        {
            let mut t = self.access_token.write().await;
            *t = token.clone();
        }

        debug!("DingTalk access token refreshed");
        Ok(token)
    }

    async fn get_token(&self) -> String {
        self.access_token.read().await.clone()
    }

    async fn start_webhook(
        &self,
        tx: mpsc::Sender<IncomingMessage>,
        port: u16,
    ) -> anyhow::Result<()> {
        use axum::Router;
        use axum::extract::Json;
        use axum::routing::post;

        let tx = std::sync::Arc::new(tx);
        let app = Router::new().route(
            "/dingtalk/callback",
            post({
                let tx = tx.clone();
                move |Json(body): Json<DingTalkCallback>| {
                    let tx = tx.clone();
                    async move {
                        let incoming = IncomingMessage {
                            platform: Platform::DingTalk,
                            user_id: body.sender_staff_id.clone().unwrap_or_default(),
                            channel_id: body.conversation_id.clone(),
                            chat_type: crate::ids::adapter::ChatType::Dm,
                            text: body.text.content.clone().unwrap_or_default(),
                            thread_id: None,
                            metadata: MessageMetadata {
                                message_id: body.msg_id.clone(),
                                channel_id: body.conversation_id.clone(),
                                thread_id: None,
                                user_display_name: body.sender_nick.clone(),
                                attachments: Vec::new(),
                                ..Default::default()
                            },
                        };

                        let _ = tx.send(incoming).await;
                        axum::Json(serde_json::json!({"msgtype": "empty"}))
                    }
                }
            }),
        );

        let addr = format!("0.0.0.0:{port}");
        let listener = tokio::net::TcpListener::bind(&addr).await?;
        info!("DingTalk webhook listening on {}", addr);
        axum::serve(listener, app).await?;
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DingTalkCallback {
    msg_id: Option<String>,
    conversation_id: Option<String>,
    sender_staff_id: Option<String>,
    sender_nick: Option<String>,
    text: DingTalkText,
    #[allow(dead_code)]
    conversation_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DingTalkText {
    content: Option<String>,
}

#[derive(Debug, Serialize)]
struct DingTalkReply {
    msgtype: String,
    text: DingTalkReplyText,
}

#[derive(Debug, Serialize)]
struct DingTalkReplyText {
    content: String,
}

#[async_trait]
impl PlatformAdapter for DingTalkAdapter {
    fn platform(&self) -> Platform {
        Platform::DingTalk
    }

    fn descriptor(&self) -> &'static PlatformDescriptor {
        &DINGTALK_DESCRIPTOR
    }

    fn env_prefix(&self) -> Option<&'static str> {
        Some("DINGTALK")
    }

    fn parse_target(&self, _target: &str) -> Option<crate::ids::adapter::ResolvedTarget> {
        None
    }

    async fn start(&self, tx: mpsc::Sender<IncomingMessage>) -> anyhow::Result<()> {
        info!("DingTalk adapter starting");

        self.refresh_token().await?;

        let port: u16 = env::var("DINGTALK_WEBHOOK_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8092);

        self.start_webhook(tx, port).await
    }

    async fn send(&self, msg: OutgoingMessage) -> anyhow::Result<()> {
        let token = self.get_token().await;
        if token.is_empty() {
            anyhow::bail!("DingTalk: no access token available");
        }

        if let Some(ref webhook_url) = msg.metadata.channel_id {
            if webhook_url.starts_with("https://") {
                let client = reqwest::Client::new();
                let body = DingTalkReply {
                    msgtype: "text".into(),
                    text: DingTalkReplyText {
                        content: msg.text.clone(),
                    },
                };
                client
                    .post(webhook_url)
                    .json(&body)
                    .timeout(Duration::from_secs(15))
                    .send()
                    .await?;
                return Ok(());
            }
        }

        let client = reqwest::Client::new();
        let body = serde_json::json!({
            "msgKey": "sampleText",
            "msgParam": serde_json::json!({"content": msg.text}).to_string(),
            "robotCode": self.robot_code,
            "userIds": [msg.metadata.channel_id.as_deref().unwrap_or("")],
        });

        let resp = client
            .post(format!("{API_BASE}/v1.0/robot/oToMessages/batchSend"))
            .header("x-acs-dingtalk-access-token", &token)
            .header("Content-Type", "application/json")
            .json(&body)
            .timeout(Duration::from_secs(15))
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            error!("DingTalk send error {}: {}", status, text);
            anyhow::bail!("DingTalk send error {status}");
        }

        debug!("DingTalk message sent");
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
        true
    }

    fn supports_files(&self) -> bool {
        false
    }
}

pub struct DingTalkRegistrar;

impl DingTalkRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl crate::ids::registrar::PlatformRegistrar for DingTalkRegistrar {
    fn platform_id(&self) -> &str {
        "dingtalk"
    }

    fn platform_name(&self) -> &str {
        "DingTalk"
    }

    fn capabilities(&self) -> crate::ids::common::PlatformCapabilities {
        crate::ids::common::PlatformCapabilities {
            platform_type: crate::ids::common::PlatformType::BotApi,
            supports_real_time: true,
            requires_public_ip: true,
            requires_cli_install: false,
            cli_name: None,
        }
    }

    async fn register(&self) -> anyhow::Result<crate::ids::common::RegistrationResult> {
        anyhow::bail!("DingTalk registration requires manual configuration. Please provide DINGTALK_APP_KEY, DINGTALK_APP_SECRET, and DINGTALK_ROBOT_CODE.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for DingTalkRegistrar {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dingtalk_max_length() {
        assert_eq!(MAX_MESSAGE_LENGTH, 6000);
    }
}