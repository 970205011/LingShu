use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Json;
use lingshu_core::Agent;
use lingshu_tools::{AppConfigRef, TextToSpeechTool, ToolContext, ToolHandler, TranscribeAudioTool, VisionAnalyzeTool};
use lingshu_types::Platform;
use tokio_util::sync::CancellationToken;

use crate::platform::{IncomingMessage, MediaRef, MessageAttachmentKind, MessageMetadata, PlatformAdapter, extract_media_from_response, response_text_after_media_extraction};

const GATEWAY_IMAGE_ANALYSIS_PROMPT: &str = "\
Describe everything visible in this image in thorough detail. Include any text, \
numbers, code, UI elements, objects, people, colors, layout, and notable context.";

const MAX_GATEWAY_EAGER_IMAGE_ANALYSES: usize = 4;
const MAX_GATEWAY_EAGER_AUDIO_TRANSCRIPTS: usize = 2;

pub fn image_attachment_sources(msg: &IncomingMessage) -> Vec<String> {
    msg.metadata
        .attachments
        .iter()
        .filter(|attachment| {
            matches!(
                attachment.kind,
                MessageAttachmentKind::Image
            )
        })
        .filter_map(|attachment| attachment.vision_source().map(str::to_string))
        .collect()
}

pub fn audio_attachment_sources(msg: &IncomingMessage) -> Vec<String> {
    msg.metadata
        .attachments
        .iter()
        .filter(|attachment| {
            matches!(
                attachment.kind,
                MessageAttachmentKind::Audio
                    | MessageAttachmentKind::Voice
            )
        })
        .filter_map(|attachment| attachment.local_path.as_deref())
        .filter(|path| !path.trim().is_empty())
        .map(str::to_string)
        .collect()
}

pub fn render_gateway_image_context(
    user_text: &str,
    image_sources: &[String],
    analyses: &[String],
    preanalysis_failures: &[String],
    skipped_count: usize,
) -> String {
    if image_sources.is_empty() {
        return user_text.to_string();
    }

    let mut lines = Vec::new();
    lines.push("*** ATTACHED IMAGES ***".to_string());
    lines.push(format!(
        "The user attached {} image(s).",
        image_sources.len()
    ));
    lines.push("Image sources:".to_string());
    for (idx, source) in image_sources.iter().enumerate() {
        lines.push(format!("- Image {}: {}", idx + 1, source));
    }
    if !analyses.is_empty() {
        lines.push(
            "Gateway pre-analysis already ran before this turn. Use it as primary context."
                .to_string(),
        );
        for (idx, analysis) in analyses.iter().enumerate() {
            lines.push(format!("Pre-analysis {}:\n{}", idx + 1, analysis));
        }
    }
    if !preanalysis_failures.is_empty() {
        lines.push(
            "Some images could not be pre-analyzed automatically. If `vision_analyze` is \
             available in this session and you need more detail, you may call it on the \
             image source(s) above."
                .to_string(),
        );
        for failure in preanalysis_failures {
            lines.push(format!("- {}", failure));
        }
    } else {
        lines.push(
            "If you need more detail than the gateway pre-analysis above, you may call \
             `vision_analyze` on one of the listed image sources if that tool is available \
             in this session."
                .to_string(),
        );
    }
    if skipped_count > 0 {
        lines.push(format!(
            "{skipped_count} additional image(s) were attached but not pre-analyzed to keep latency bounded."
        ));
    }
    lines.push("*** END ATTACHED IMAGES ***".to_string());

    let block = lines.join("\n");
    if user_text.trim().is_empty() {
        block
    } else {
        format!("{user_text}\n\n{block}")
    }
}

pub fn render_gateway_audio_context(
    user_text: &str,
    audio_sources: &[String],
    transcripts: &[String],
    transcription_failures: &[String],
    skipped_count: usize,
) -> String {
    if audio_sources.is_empty() {
        return user_text.to_string();
    }

    let mut lines = Vec::new();
    lines.push("*** ATTACHED AUDIO ***".to_string());
    lines.push(format!(
        "The user attached {} audio file(s) or voice note(s).",
        audio_sources.len()
    ));
    lines.push("Audio sources:".to_string());
    for (idx, source) in audio_sources.iter().enumerate() {
        lines.push(format!("- Audio {}: {}", idx + 1, source));
    }
    if !transcripts.is_empty() {
        lines.push(
            "Gateway transcription already ran before this turn. Use it as primary context."
                .to_string(),
        );
        for (idx, transcript) in transcripts.iter().enumerate() {
            lines.push(format!("Transcript {}:\n{}", idx + 1, transcript));
        }
    }
    if !transcription_failures.is_empty() {
        lines.push(
            "Some audio attachments could not be transcribed automatically. If \
             `transcribe_audio` is available in this session and you need more detail, \
             you may call it on one of the local audio paths above."
                .to_string(),
        );
        for failure in transcription_failures {
            lines.push(format!("- {}", failure));
        }
    }
    if skipped_count > 0 {
        lines.push(format!(
            "{skipped_count} additional audio attachment(s) were not pre-transcribed to keep latency bounded."
        ));
    }
    lines.push("*** END ATTACHED AUDIO ***".to_string());

    let block = lines.join("\n");
    if user_text.trim().is_empty() {
        block
    } else {
        format!("{user_text}\n\n{block}")
    }
}

pub async fn build_effective_text(agent: &Agent, msg: &IncomingMessage) -> String {
    let session_key = format!("gateway-{}", message_origin_recipient(msg));
    let platform_key = msg.platform.to_string();
    let base_text = crate::commands::enrich_text_for_skill_slash(&msg.text, Some(&session_key), Some(&platform_key));
    let image_sources = image_attachment_sources(msg);
    let audio_sources = audio_attachment_sources(msg);
    if image_sources.is_empty() && audio_sources.is_empty() {
        return base_text;
    }

    let provider = agent.provider_handle().await;
    let auxiliary = agent.auxiliary_config().await;
    let (_, stt, _) = agent.media_config().await;
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let session_key = format!(
        "gateway-image-preanalysis-{}",
        message_origin_recipient(msg)
    );
    let config = AppConfigRef {
        lingshu_home: lingshu_core::lingshu_home(),
        auxiliary_provider: auxiliary.provider,
        auxiliary_model: auxiliary.model,
        auxiliary_base_url: auxiliary.base_url,
        auxiliary_api_key_env: auxiliary.api_key_env,
        stt_provider: Some(stt.provider),
        stt_whisper_model: Some(stt.whisper_model),
        ..Default::default()
    };

    let mut effective_text = base_text;
    let mut analyses = Vec::new();
    let mut failures = Vec::new();
    for (idx, source) in image_sources
        .iter()
        .take(MAX_GATEWAY_EAGER_IMAGE_ANALYSES)
        .enumerate()
    {
        let ctx = ToolContext {
            task_id: format!("gateway-image-preanalysis-{}", idx + 1),
            cwd: cwd.clone(),
            session_id: session_key.clone(),
            user_task: None,
            cancel: CancellationToken::new(),
            config: config.clone(),
            state_db: None,
            platform: msg.platform,
            process_table: None,
            provider: Some(provider.clone()),
            tool_registry: None,
            delegate_depth: 0,
            delegate_agent_id: None,
            delegate_parent_id: None,
            sub_agent_runner: None,
            delegation_event_tx: None,
            clarify_tx: None,
            approval_tx: None,
            on_skills_changed: None,
            gateway_sender: None,
            origin_chat: None,
            session_key: Some(session_key.clone()),
            todo_store: None,
            current_tool_call_id: None,
            current_tool_name: None,
            injected_messages: None,
            tool_progress_tx: None,
            watch_notification_tx: None,
            mutation_turn: None,
            lsp_gate: None,
            kanban_task_id: None,
        };

        match VisionAnalyzeTool.execute(
            serde_json::json!({
                "image_source": source,
                "prompt": GATEWAY_IMAGE_ANALYSIS_PROMPT,
                "detail": "high",
            }),
            &ctx,
        ).await
        {
            Ok(analysis) => analyses.push(analysis),
            Err(error) => failures.push(format!("Image {} ({source}): {error}", idx + 1)),
        }
    }

    if !image_sources.is_empty() {
        effective_text = render_gateway_image_context(
            &effective_text,
            &image_sources,
            &analyses,
            &failures,
            image_sources
                .len()
                .saturating_sub(MAX_GATEWAY_EAGER_IMAGE_ANALYSES),
        );
    }

    let mut transcripts = Vec::new();
    let mut transcription_failures = Vec::new();
    for (idx, source) in audio_sources
        .iter()
        .take(MAX_GATEWAY_EAGER_AUDIO_TRANSCRIPTS)
        .enumerate()
    {
        let ctx = ToolContext {
            task_id: format!("gateway-audio-pretranscribe-{}", idx + 1),
            cwd: cwd.clone(),
            session_id: session_key.clone(),
            user_task: None,
            cancel: CancellationToken::new(),
            config: config.clone(),
            state_db: None,
            platform: msg.platform,
            process_table: None,
            provider: None,
            tool_registry: None,
            delegate_depth: 0,
            delegate_agent_id: None,
            delegate_parent_id: None,
            sub_agent_runner: None,
            delegation_event_tx: None,
            clarify_tx: None,
            approval_tx: None,
            on_skills_changed: None,
            gateway_sender: None,
            origin_chat: None,
            session_key: Some(session_key.clone()),
            todo_store: None,
            current_tool_call_id: None,
            current_tool_name: None,
            injected_messages: None,
            tool_progress_tx: None,
            watch_notification_tx: None,
            mutation_turn: None,
            lsp_gate: None,
            kanban_task_id: None,
        };

        match TranscribeAudioTool.execute(serde_json::json!({ "file_path": source }), &ctx).await
        {
            Ok(transcript) => transcripts.push(transcript),
            Err(error) => {
                transcription_failures.push(format!("Audio {} ({source}): {error}", idx + 1))
            }
        }
    }

    if !audio_sources.is_empty() {
        effective_text = render_gateway_audio_context(
            &effective_text,
            &audio_sources,
            &transcripts,
            &transcription_failures,
            audio_sources
                .len()
                .saturating_sub(MAX_GATEWAY_EAGER_AUDIO_TRANSCRIPTS),
        );
    }

    effective_text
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
    match thread_id.filter(|thread_id| !thread_id.is_empty()) {
        Some(thread_id) => format!("{chat_id}:{thread_id}"),
        None => chat_id.to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GatewayVoiceMode {
    Off,
    VoiceOnly,
    All,
}

impl GatewayVoiceMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off (text only)",
            Self::VoiceOnly => "On (voice reply to voice messages)",
            Self::All => "TTS (voice reply to all messages)",
        }
    }
}

fn gateway_voice_mode_path() -> PathBuf {
    lingshu_core::lingshu_home().join("gateway_voice_mode.json")
}

pub fn load_gateway_voice_modes_from(path: &Path) -> std::collections::HashMap<String, GatewayVoiceMode> {
    let Ok(content) = std::fs::read_to_string(path) else {
        return std::collections::HashMap::new();
    };
    let Ok(raw) = serde_json::from_str::<std::collections::HashMap<String, String>>(&content) else {
        return std::collections::HashMap::new();
    };

    raw.into_iter()
        .filter_map(|(chat_id, mode)| {
            let parsed = match mode.as_str() {
                "off" => GatewayVoiceMode::Off,
                "voice_only" => GatewayVoiceMode::VoiceOnly,
                "all" => GatewayVoiceMode::All,
                _ => return None,
            };
            Some((chat_id, parsed))
        })
        .collect()
}

pub fn save_gateway_voice_modes_to(
    path: &Path,
    modes: &std::collections::HashMap<String, GatewayVoiceMode>,
) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let raw: std::collections::HashMap<&str, &str> = modes
        .iter()
        .map(|(chat_id, mode)| {
            let mode = match mode {
                GatewayVoiceMode::Off => "off",
                GatewayVoiceMode::VoiceOnly => "voice_only",
                GatewayVoiceMode::All => "all",
            };
            (chat_id.as_str(), mode)
        })
        .collect();
    std::fs::write(path, serde_json::to_vec_pretty(&raw)?)?;
    Ok(())
}

pub fn incoming_message_is_voice_origin(msg: &IncomingMessage) -> bool {
    let has_voice_note = msg
        .metadata
        .attachments
        .iter()
        .any(|attachment| attachment.kind == MessageAttachmentKind::Voice);
    if has_voice_note {
        return true;
    }

    let has_audio = msg.metadata.attachments.iter().any(|attachment| {
        matches!(
            attachment.kind,
            MessageAttachmentKind::Audio
                | MessageAttachmentKind::Voice
        )
    });
    has_audio && msg.text.trim().is_empty()
}

pub async fn maybe_send_voice_reply(
    agent: &Agent,
    adapter: Option<Arc<dyn PlatformAdapter>>,
    msg: &IncomingMessage,
    response: &str,
    mode: GatewayVoiceMode,
) {
    let Some(adapter) = adapter else {
        return;
    };
    if mode == GatewayVoiceMode::Off {
        return;
    }
    if mode == GatewayVoiceMode::VoiceOnly && !incoming_message_is_voice_origin(msg) {
        return;
    }

    let (cleaned, media_refs) = extract_media_from_response(response);
    if media_refs
        .iter()
        .any(|media_ref| MediaRef::detect_audio(&media_ref.path))
    {
        return;
    }
    let Some(text) =
        response_text_after_media_extraction(response, &cleaned, &media_refs)
    else {
        return;
    };
    let Some(text) = lingshu_tools::sanitize_text_for_tts(text.trim(), 4000) else {
        return;
    };

    let (tts, _, _) = agent.media_config().await;
    let ctx = ToolContext {
        task_id: "gateway-auto-tts".into(),
        cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        session_id: format!("gateway-auto-tts-{}", message_origin_recipient(msg)),
        user_task: None,
        cancel: CancellationToken::new(),
        config: AppConfigRef {
            lingshu_home: lingshu_core::lingshu_home(),
            tts_provider: Some(tts.provider),
            tts_voice: Some(tts.voice),
            tts_rate: tts.rate,
            tts_model: tts.model,
            tts_elevenlabs_voice_id: tts.elevenlabs_voice_id,
            tts_elevenlabs_model_id: tts.elevenlabs_model_id,
            tts_elevenlabs_api_key_env: Some(tts.elevenlabs_api_key_env),
            ..Default::default()
        },
        state_db: None,
        platform: msg.platform,
        process_table: None,
        provider: None,
        tool_registry: None,
        delegate_depth: 0,
        delegate_agent_id: None,
        delegate_parent_id: None,
        sub_agent_runner: None,
        delegation_event_tx: None,
        clarify_tx: None,
        approval_tx: None,
        on_skills_changed: None,
        gateway_sender: None,
        origin_chat: None,
        session_key: Some(message_origin_recipient(msg)),
        todo_store: None,
        current_tool_call_id: None,
        current_tool_name: None,
        injected_messages: None,
        tool_progress_tx: None,
        watch_notification_tx: None,
        mutation_turn: None,
        lsp_gate: None,
        kanban_task_id: None,
    };

    let result = match TextToSpeechTool.execute(serde_json::json!({ "text": text }), &ctx).await
    {
        Ok(output) => output,
        Err(error) => {
            tracing::warn!(platform = ?msg.platform, error = %error, "gateway auto TTS failed");
            return;
        }
    };

    let Some(audio_path) = lingshu_tools::extract_audio_path_from_tts_output(&result)
    else {
        tracing::warn!("gateway auto TTS returned no usable audio path");
        return;
    };

    if let Err(error) = adapter.send_voice(&audio_path, None, &msg.metadata).await {
        tracing::warn!(
            platform = ?msg.platform,
            path = %audio_path,
            error = %error,
            "gateway auto voice delivery failed"
        );
    }

    let temp_tts_dir = std::env::temp_dir().join("lingshu_tts");
    if Path::new(&audio_path).starts_with(&temp_tts_dir) {
        let _ = tokio::fs::remove_file(&audio_path).await;
    }
}