use anyhow::Result;
use async_trait::async_trait;
use serde::Deserialize;
use std::time::Duration;

use crate::ids::{common::*, registrar::PlatformRegistrar};

#[derive(Debug, Deserialize)]
struct DeviceCodeResponse {
    code: i32,
    msg: String,
    data: Option<DeviceCodeData>,
}

#[derive(Debug, Deserialize)]
struct DeviceCodeData {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: i32,
    interval: i32,
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    code: i32,
    msg: String,
    data: Option<TokenData>,
}

#[derive(Debug, Deserialize)]
struct TokenData {
    client_id: String,
    client_secret: String,
    user_info: Option<FeishuUserInfo>,
}

#[derive(Debug, Deserialize)]
struct FeishuUserInfo {
    open_id: String,
    tenant_brand: String,
}

pub struct FeishuRegistrar {
    client: reqwest::Client,
    domain: String,
}

impl FeishuRegistrar {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            domain: "https://accounts.feishu.cn".to_string(),
        }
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

    async fn register(&self) -> Result<RegistrationResult> {
        let device_code = self.get_device_code().await?;
        let qr_url = format!(
            "{}?user_code={}&from=sdk&source=rust-sdk&tp=sdk",
            device_code.verification_uri, device_code.user_code
        );

        println!();
        println!("  📱 请使用飞书扫描以下二维码：");
        println!("  {}", qr_url);
        println!("  ⏱️ 二维码有效期 {} 秒", device_code.expires_in);
        println!();
        println!("  等待扫码确认中...（按 Ctrl+C 取消）");

        let interval = std::cmp::max(device_code.interval, 3);
        let max_wait = device_code.expires_in;
        let mut elapsed = 0;

        loop {
            tokio::time::sleep(Duration::from_secs(interval as u64)).await;
            elapsed += interval;

            if elapsed >= max_wait {
                anyhow::bail!("QR code expired");
            }

            match self.get_token(&device_code.device_code).await {
                Ok(token) => {
                    return Ok(RegistrationResult {
                        app_id: token.client_id,
                        app_secret: token.client_secret,
                        extra_config: None,
                        user_info: token.user_info.map(|u| UserInfo {
                            open_id: u.open_id,
                            tenant_brand: u.tenant_brand,
                        }),
                    });
                }
                Err(e) => {
                    if e.to_string().contains("authorization_pending") {
                        continue;
                    }
                    if e.to_string().contains("slow_down") {
                        continue;
                    }
                    return Err(e);
                }
            }
        }
    }
}

impl FeishuRegistrar {
    async fn get_device_code(&self) -> Result<DeviceCodeData> {
        let url = format!("{}/open-apis/authen/v1/device/code", self.domain);
        let response = self.client.post(&url).send().await?;
        let body: DeviceCodeResponse = response.json().await?;

        if body.code != 0 {
            anyhow::bail!("Failed to get device code: {}", body.msg);
        }

        body.data.ok_or_else(|| anyhow::anyhow!("No device code data"))
    }

    async fn get_token(&self, device_code: &str) -> Result<TokenData> {
        let url = format!("{}/open-apis/authen/v1/device/token", self.domain);
        let response = self.client
            .post(&url)
            .form(&[("device_code", device_code)])
            .send()
            .await?;
        let body: TokenResponse = response.json().await?;

        match body.code {
            0 => body.data.ok_or_else(|| anyhow::anyhow!("No token data")),
            90012 => anyhow::bail!("authorization_pending"),
            90013 => anyhow::bail!("slow_down"),
            90014 => anyhow::bail!("expired_token"),
            90015 => anyhow::bail!("access_denied"),
            _ => anyhow::bail!("Failed to get token: {}", body.msg),
        }
    }
}

impl Default for FeishuRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
