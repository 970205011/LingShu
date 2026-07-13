//! # advanced — Advanced tool implementations
//!
//! Provides real implementations for media-generation tools when API keys
//! are present, plus stub implementations for tools requiring additional
//! external infrastructure.
//!
//! ## Image Generation
//!
//! `GenerateImageTool` now only supports OpenAI-compatible image generation
//! endpoints. Generated images are saved to `~/.lingshu/generated/` and
//! returned as `MEDIA:/absolute/path` so gateway platforms can deliver them natively.

use async_trait::async_trait;
use lingshu_llm::{GeneratedImage, ImageGenData, ImageGenResponse};
use serde::Deserialize;
use serde_json::json;
use std::path::Path;

use lingshu_types::{Platform, ToolError, ToolSchema};

use crate::registry::{ToolContext, ToolHandler};

// ─── GenerateImageTool ────────────────────────────────────────────────

pub struct GenerateImageTool;

#[derive(Debug, Deserialize)]
struct GenerateImageArgs {
    prompt: String,
    #[serde(default)]
    size: Option<String>,
    #[serde(default)]
    aspect_ratio: Option<String>,
    #[serde(default)]
    quality: Option<String>,
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    count: Option<u8>,
}

impl GenerateImageTool {
    fn has_backend() -> bool {
        std::env::var("OPENAI_API_KEY").is_ok()
    }
}

#[derive(Debug, Clone, Copy, Default)]
enum AspectRatio {
    #[default]
    Square,
    Landscape169,
    Landscape43,
    Portrait169,
    Portrait43,
    Ultrawide,
}

impl AspectRatio {
    fn default_dimensions(&self) -> (u32, u32) {
        match self {
            AspectRatio::Square => (1024, 1024),
            AspectRatio::Landscape169 => (1792, 1024),
            AspectRatio::Landscape43 => (1024, 768),
            AspectRatio::Portrait169 => (1024, 1792),
            AspectRatio::Portrait43 => (768, 1024),
            AspectRatio::Ultrawide => (1792, 1024),
        }
    }

    fn dall_e_size(&self) -> &'static str {
        match self {
            AspectRatio::Portrait169 | AspectRatio::Portrait43 => "1024x1792",
            AspectRatio::Landscape169 | AspectRatio::Landscape43 | AspectRatio::Ultrawide => "1792x1024",
            AspectRatio::Square => "1024x1024",
        }
    }

    fn count_or_default(&self) -> u8 {
        1
    }
}

#[derive(Debug, Clone, Copy, Default)]
enum ImageFormat {
    #[default]
    Png,
    Jpeg,
    Webp,
}

impl ImageFormat {
    fn extension(&self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Webp => "webp",
        }
    }
}

#[derive(Debug, Clone, Default)]
struct ImageGenOptions {
    aspect_ratio: AspectRatio,
    quality: String,
    format: ImageFormat,
    count: u8,
}

impl ImageGenOptions {
    fn aspect_ratio_or_default(&self) -> AspectRatio {
        self.aspect_ratio
    }
    fn count_or_default(&self) -> u8 {
        self.count.max(1)
    }
}

#[async_trait]
impl ToolHandler for GenerateImageTool {
    fn name(&self) -> &'static str {
        "generate_image"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["image_generate"]
    }
    fn toolset(&self) -> &'static str {
        "media"
    }
    fn emoji(&self) -> &'static str {
        "🎨"
    }

    fn schema(&self) -> ToolSchema {
        ToolSchema {
            name: "generate_image".into(),
            description: "Generate an image from a text prompt using an OpenAI-compatible image generation endpoint.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "prompt": { "type": "string", "description": "Text description of the image to generate" },
                    "size": { "type": "string", "enum": ["square", "landscape", "portrait"], "description": "Image size preference" },
                    "aspect_ratio": { "type": "string", "description": "Aspect ratio override" },
                    "quality": { "type": "string", "enum": ["standard", "hd"], "description": "Image quality" },
                    "format": { "type": "string", "enum": ["png", "jpeg", "webp"], "description": "Output image format" },
                    "count": { "type": "integer", "description": "Number of images to generate", "minimum": 1, "maximum": 4 }
                },
                "required": ["prompt"]
            }),
            strict: None,
        }
    }

    async fn execute(
        &self,
        args: serde_json::Value,
        ctx: &ToolContext,
    ) -> Result<String, ToolError> {
        if !Self::has_backend() {
            return Err(ToolError::Unavailable {
                tool: "generate_image".into(),
                reason: "OPENAI_API_KEY is not set; image generation unavailable.".into(),
            });
        }

        let args: GenerateImageArgs = serde_json::from_value(args)
            .map_err(|e| ToolError::InvalidArgs {
                tool: "generate_image".into(),
                message: e.to_string(),
            })?;

        let aspect_ratio = parse_aspect_ratio(args.size.as_deref(), args.aspect_ratio.as_deref())?;
        let quality = args.quality.as_deref().unwrap_or("standard");
        let format = parse_output_format(args.format.as_deref());
        let count = args.count.unwrap_or(1).max(1).min(4);

        let out_dir = ctx.config.lingshu_home.join("generated");
        tokio::fs::create_dir_all(&out_dir)
            .await
            .map_err(|e| ToolError::Other(format!("create generated dir: {e}")))?;

        let mut images = Vec::new();
        for _ in 0..count {
            let path = tempfile::NamedTempFile::new()
                .map_err(|e| ToolError::Other(format!("temp image file error: {e}")))?;
            generate_openai(
                &args.prompt,
                aspect_ratio,
                quality,
                path.path(),
            )
            .await?;
            let bytes = std::fs::read(path.path())
                .map_err(|e| ToolError::Other(format!("image read failed: {e}")))?;
            let (width, height) = aspect_ratio.default_dimensions();
            images.push(GeneratedImage {
                data: ImageGenData::Bytes(bytes),
                width,
                height,
                mime_type: "image/png".into(),
                seed: None,
            });
        }

        let response = ImageGenResponse {
            images,
            provider: "openai".into(),
            model: "dall-e-3".into(),
            latency_ms: 0,
            enhanced_prompt: None,
        };

        let paths = persist_generated_images(&out_dir, response.images, format).await?;
        Ok(paths.into_iter().map(|p| format!("MEDIA:{p}")).collect::<Vec<_>>().join("\n"))
    }
}

async fn generate_openai(
    prompt: &str,
    aspect_ratio: AspectRatio,
    quality: &str,
    out_path: &Path,
) -> Result<(), ToolError> {
    let api_key = std::env::var("OPENAI_API_KEY").unwrap_or_default();
    let client = reqwest::Client::new();

    let body = json!({
        "model": "dall-e-3",
        "prompt": prompt,
        "n": 1,
        "size": aspect_ratio.dall_e_size(),
        "quality": quality,
        "response_format": "url"
    });

    let resp = client
        .post("https://api.openai.com/v1/images/generations")
        .bearer_auth(&api_key)
        .json(&body)
        .timeout(std::time::Duration::from_secs(120))
        .send()
        .await
        .map_err(|e| ToolError::Other(format!("DALL-E request failed: {e}")))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(ToolError::Other(format!(
            "DALL-E API error {status}: {text}"
        )));
    }

    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| ToolError::Other(format!("DALL-E response parse error: {e}")))?;

    let image_url = json["data"][0]["url"]
        .as_str()
        .ok_or_else(|| ToolError::Other("DALL-E response missing image URL".into()))?;

    download_image(image_url, out_path).await
}

// ─── Shared download helper ───────────────────────────────────────────

/// Download an image URL and write raw bytes to `out_path`.
async fn download_image(url: &str, out_path: &Path) -> Result<(), ToolError> {
    let resp = reqwest::get(url)
        .await
        .map_err(|e| ToolError::Other(format!("Image download failed: {e}")))?;
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| ToolError::Other(format!("Image read failed: {e}")))?;
    tokio::fs::write(out_path, &bytes)
        .await
        .map_err(|e| ToolError::Other(format!("Image write failed: {e}")))
}

fn imagegen_error(tool: &str, message: &str) -> ToolError {
    ToolError::ExecutionFailed {
        tool: tool.into(),
        message: message.to_string(),
    }
}

fn parse_aspect_ratio(
    size: Option<&str>,
    aspect_ratio: Option<&str>,
) -> Result<AspectRatio, ToolError> {
    if let Some(value) = aspect_ratio {
        return match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(AspectRatio::Square),
            "square" => Ok(AspectRatio::Square),
            "landscape" | "landscape_16_9" => Ok(AspectRatio::Landscape169),
            "landscape_4_3" => Ok(AspectRatio::Landscape43),
            "portrait" | "portrait_16_9" => Ok(AspectRatio::Portrait169),
            "portrait_4_3" => Ok(AspectRatio::Portrait43),
            "ultrawide" => Ok(AspectRatio::Ultrawide),
            other => Err(ToolError::InvalidArgs {
                tool: "generate_image".into(),
                message: format!("Unsupported aspect_ratio '{other}'"),
            }),
        };
    }

    Ok(match size.unwrap_or("square") {
        "landscape" => AspectRatio::Landscape169,
        "portrait" => AspectRatio::Portrait169,
        _ => AspectRatio::Square,
    })
}

fn parse_output_format(format: Option<&str>) -> ImageFormat {
    match format.map(|value| value.trim().to_ascii_lowercase()) {
        Some(value) if value == "jpeg" || value == "jpg" => ImageFormat::Jpeg,
        Some(value) if value == "webp" => ImageFormat::Webp,
        _ => ImageFormat::Png,
    }
}

fn extension_for_mime(mime_type: &str, fallback: ImageFormat) -> &'static str {
    match mime_type {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/webp" => "webp",
        "image/png" => "png",
        _ => fallback.extension(),
    }
}

async fn persist_generated_images(
    out_dir: &Path,
    images: Vec<GeneratedImage>,
    fallback_format: ImageFormat,
) -> Result<Vec<String>, ToolError> {
    let mut paths = Vec::with_capacity(images.len());
    for image in images {
        let ext = extension_for_mime(&image.mime_type, fallback_format);
        let file_name = format!("{}.{}", uuid::Uuid::new_v4().simple(), ext);
        let out_path = out_dir.join(file_name);
        match image.data {
            ImageGenData::Bytes(bytes) => {
                tokio::fs::write(&out_path, &bytes)
                    .await
                    .map_err(|e| ToolError::Other(format!("Image write failed: {e}")))?;
            }
            ImageGenData::Url(url) => download_image(&url, &out_path).await?,
        }
        paths.push(out_path.to_string_lossy().to_string());
    }
    Ok(paths)
}

// ─── SendMessageTool ──────────────────────────────────────────────────

pub struct SendMessageTool;

#[async_trait]
impl ToolHandler for SendMessageTool {
    fn name(&self) -> &'static str {
        "send_message"
    }

    fn toolset(&self) -> &'static str {
        "messaging"
    }

    fn emoji(&self) -> &'static str {
        "📨"
    }

    fn is_available(&self) -> bool {
        true
    }

    fn check_fn(&self, ctx: &ToolContext) -> bool {
        ctx.platform != Platform::Cron && ctx.gateway_sender.is_some()
    }

    fn schema(&self) -> ToolSchema {
        ToolSchema {
            name: "send_message".into(),
            description:
                "Send a message to a user via a platform channel, or list available targets.\n\n\
                IMPORTANT: When the user asks to send to a specific channel or person, \
                call send_message(action='list') FIRST to see available targets, then \
                send to the correct one. If the user names only a platform \
                (for example 'telegram'), use the platform home channel."
                    .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["send", "list"],
                        "description": "Action: 'send' sends a message, 'list' returns available targets."
                    },
                    "target": {
                        "type": "string",
                        "description": "Preferred delivery target. Format: 'platform' (home channel), 'platform:recipient', or 'platform:chat_id:thread_id'. Examples: 'telegram', 'telegram:-1001234567890:17', 'discord:#bot-home', 'email:alice@example.com'."
                    },
                    "platform": {
                        "type": "string",
                        "description": "Backward-compatible platform field when 'target' is not provided."
                    },
                    "recipient": {
                        "type": "string",
                        "description": "Backward-compatible recipient field. Empty or omitted uses the platform home channel."
                    },
                    "message": {
                        "type": "string",
                        "description": "Message content to send"
                    }
                },
                "required": []
            }),
            strict: None,
        }
    }

    async fn execute(
        &self,
        args: serde_json::Value,
        ctx: &ToolContext,
    ) -> Result<String, ToolError> {
        let action = args["action"].as_str().unwrap_or("send");

        let sender = ctx
            .gateway_sender
            .as_ref()
            .ok_or_else(|| ToolError::Unavailable {
                tool: "send_message".into(),
                reason: "Gateway not running — send_message requires an active gateway.".into(),
            })?;

        if action == "list" {
            return match sender.list_targets().await {
                Ok(targets) => Ok(json!({ "targets": targets }).to_string()),
                Err(e) => Err(ToolError::Other(format!("Failed to list targets: {e}"))),
            };
        }

        let (platform, recipient) = parse_send_target(&args)?;
        let message = args["message"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArgs {
                tool: "send_message".into(),
                message: "'message' is required when action='send'".into(),
            })?;

        match sender.send_message(platform, recipient, message).await {
            Ok(()) => Ok(json!({
                "status": "sent",
                "platform": platform,
                "recipient": recipient,
            })
            .to_string()),
            Err(e) => Err(ToolError::Other(format!("Send failed: {e}"))),
        }
    }
}

fn parse_send_target(args: &serde_json::Value) -> Result<(&str, &str), ToolError> {
    if let Some(target) = args["target"].as_str() {
        let trimmed = target.trim();
        if trimmed.is_empty() {
            return Err(ToolError::InvalidArgs {
                tool: "send_message".into(),
                message: "'target' cannot be empty when provided".into(),
            });
        }

        if let Some((platform, recipient)) = trimmed.split_once(':') {
            return Ok((platform.trim(), recipient.trim()));
        }

        return Ok((trimmed, ""));
    }

    let platform = args["platform"]
        .as_str()
        .ok_or_else(|| ToolError::InvalidArgs {
            tool: "send_message".into(),
            message: "Either 'target' or 'platform' is required when action='send'".into(),
        })?;
    let recipient = args["recipient"].as_str().unwrap_or("");
    Ok((platform, recipient))
}

inventory::submit!(&SendMessageTool as &dyn ToolHandler);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::GatewaySender;
    use async_trait::async_trait;

    struct MockGatewaySender;

    #[async_trait]
    impl GatewaySender for MockGatewaySender {
        async fn send_message(
            &self,
            _platform: &str,
            _recipient: &str,
            _message: &str,
        ) -> Result<(), String> {
            Ok(())
        }

        async fn list_targets(&self) -> Result<Vec<String>, String> {
            Ok(vec!["telegram".into()])
        }
    }

    #[test]
    fn generate_image_unavailable_without_key() {
        assert_eq!(
            GenerateImageTool.is_available(),
            GenerateImageTool::has_backend()
        );
    }

    #[test]
    fn send_message_is_available() {
        assert!(SendMessageTool.is_available());
    }

    #[test]
    fn send_message_check_fn_requires_gateway_sender() {
        let ctx = ToolContext::test_context();
        assert!(!SendMessageTool.check_fn(&ctx));

        let mut ctx = ToolContext::test_context();
        ctx.gateway_sender = Some(std::sync::Arc::new(MockGatewaySender));
        assert!(SendMessageTool.check_fn(&ctx));
    }

    #[tokio::test]
    async fn send_message_requires_gateway_sender() {
        let ctx = ToolContext::test_context();
        let result = SendMessageTool
            .execute(
                json!({"action": "send", "platform": "telegram", "recipient": "123", "message": "hi"}),
                &ctx,
            )
            .await;
        assert!(result.is_err());
    }
}
