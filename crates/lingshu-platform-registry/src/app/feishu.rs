use anyhow::Result;
use async_trait::async_trait;
use serde::Deserialize;
use std::time::Duration;

use crate::ids::{common::*, registrar::PlatformRegistrar};

/// 飞书 OAuth 2.0 Device Authorization Grant 响应（begin 阶段）。
/// 端点：POST https://accounts.feishu.cn/oauth/v1/app/registration
///
/// 参考飞书 CLI 实现：larksuite/cli/internal/auth/app_registration.go
#[derive(Debug, Deserialize)]
struct BeginResponse {
    device_code: String,
    user_code: String,
    expires_in: i32,
    interval: i32,
}

/// 飞书 OAuth 2.0 Device Authorization Grant 响应（poll 阶段）。
/// 成功时返回 client_id 与 client_secret。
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
    /// 账号域名（飞书：accounts.feishu.cn；Lark：accounts.larksuite.com）
    accounts_domain: String,
    /// 开放平台域名（飞书：open.feishu.cn；Lark：open.larksuite.com）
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

    /// 请求开始注册流程，获取 device_code 与用户确认链接。
    async fn begin_registration(&self) -> Result<BeginResponse> {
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

    /// 轮询注册结果，等待用户扫码确认。
    async fn poll_registration(&self, device_code: &str) -> Result<PollResponse> {
        let url = format!("{}/oauth/v1/app/registration", self.accounts_domain);
        let response = self
            .client
            .post(&url)
            .form(&[("action", "poll"), ("device_code", device_code)])
            .send()
            .await?;

        // 即使非 2xx 也尝试解析 JSON，因为飞书在 pending 状态会返回 400 + error 字段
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

    async fn register(&self) -> Result<RegistrationResult> {
        let begin = self.begin_registration().await?;

        // 拼接 verification URL，参考飞书 CLI 的 BuildVerificationURL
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
                    // 成功条件：error 为空且 client_id 存在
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
                    // 网络错误等临时性问题，继续轮询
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
