pub use lingshu_platform_registry::ids::adapter::{
    ChatType,
    ClarifyPrompt,
    DeliveryExperience,
    IncomingMessage,
    MessageAttachment,
    MessageAttachmentKind,
    MessageMetadata,
    OutgoingMessage,
    PlatformAdapter,
    PlatformDescriptor,
    ResolvedTarget,
    WebhookDelivery,
    platform_env_prefix,
};

use regex::Regex;
use std::collections::BTreeMap;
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

    pub fn get_by_platform(platform: lingshu_types::Platform) -> Option<&'static PlatformDescriptor> {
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

pub fn looks_like_named_target(value: &str) -> bool {
    value.starts_with('#') || value.contains('/') || value.contains(" (") || value.contains(' ')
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

pub fn parse_prefixed_thread_target(target: &str, prefixes: &[&str]) -> Option<ResolvedTarget> {
    let trimmed = target.trim();
    if trimmed.is_empty() || looks_like_named_target(trimmed) {
        return None;
    }
    if let Some((channel_id, thread_id)) = trimmed.split_once(':')
        && prefixes.iter().any(|p| channel_id.starts_with(*p))
    {
        return Some(ResolvedTarget {
            channel_id: channel_id.to_string(),
            thread_id: Some(thread_id.to_string()),
        });
    }
    if prefixes.iter().any(|p| trimmed.starts_with(*p)) {
        return Some(ResolvedTarget {
            channel_id: trimmed.to_string(),
            thread_id: None,
        });
    }
    None
}

pub fn format_image_attachment_block(attachments: &[MessageAttachment]) -> Option<String> {
    let image_sources: Vec<&str> = attachments
        .iter()
        .filter(|a| a.kind == MessageAttachmentKind::Image)
        .filter_map(MessageAttachment::vision_source)
        .collect();

    if image_sources.is_empty() {
        return None;
    }

    let image_list = image_sources.join(", ");
    let count = image_sources.len();
    Some(format!(
        "*** ATTACHED IMAGES - ACTION REQUIRED ***\n\
         The user has attached {count} image source(s): {image_list}\n\
         You MUST call vision_analyze for EACH image before responding.\n\
         - Use tool: vision_analyze\n\
         - Parameter: image_source = <the source above>\n\
         - DO NOT use browser_vision (that captures web pages, not user image inputs)\n\
         - If the source is a local file, DO NOT use read_file on it (binary file)\n\
         *** END ATTACHED IMAGES ***"
    ))
}

#[derive(Debug, Clone, PartialEq)]
pub struct MediaRef {
    pub path: String,
    pub is_image: bool,
}

impl MediaRef {
    pub fn detect_image(path: &str) -> bool {
        let p = path.to_ascii_lowercase();
        p.ends_with(".jpg")
            || p.ends_with(".jpeg")
            || p.ends_with(".png")
            || p.ends_with(".gif")
            || p.ends_with(".webp")
            || p.ends_with(".svg")
            || p.ends_with(".bmp")
    }

    pub fn detect_audio(path: &str) -> bool {
        let p = path.to_ascii_lowercase();
        p.ends_with(".ogg")
            || p.ends_with(".opus")
            || p.ends_with(".mp3")
            || p.ends_with(".wav")
            || p.ends_with(".m4a")
            || p.ends_with(".aac")
            || p.ends_with(".flac")
    }
}

pub fn extract_media_from_response(text: &str) -> (String, Vec<MediaRef>) {
    let (cleaned, mut refs) = extract_bracketed_media_from_response(text);
    let (cleaned, raw_refs) = extract_raw_media_from_response(&cleaned);
    refs.extend(raw_refs);
    let (cleaned, local_refs) = extract_local_files_from_response(&cleaned);
    refs.extend(local_refs);
    dedupe_media_refs(&mut refs);
    (normalize_media_cleaned_text(&cleaned), refs)
}

pub fn response_text_after_media_extraction(
    original: &str,
    cleaned: &str,
    media_refs: &[MediaRef],
) -> Option<String> {
    let cleaned = cleaned.trim();
    if !cleaned.is_empty() {
        return Some(cleaned.to_string());
    }
    if media_refs.is_empty() {
        let original = original.trim();
        if !original.is_empty() {
            return Some(original.to_string());
        }
    }
    None
}

fn extract_bracketed_media_from_response(text: &str) -> (String, Vec<MediaRef>) {
    let mut refs = Vec::new();
    let mut cleaned = String::with_capacity(text.len());
    let mut remaining = text;

    while let Some(open) = remaining.find('[') {
        let after_bracket = &remaining[open + 1..];
        let prefix_end = parse_media_prefix(after_bracket);

        if let Some((prefix_len, _tag)) = prefix_end {
            let rest = &after_bracket[prefix_len..];
            if let Some(close) = rest.find(']') {
                let path = rest[..close].trim().to_string();
                if !path.is_empty() {
                    refs.push(MediaRef {
                        is_image: MediaRef::detect_image(&path),
                        path,
                    });
                }
                cleaned.push_str(&remaining[..open]);
                let consumed = open + 1 + after_bracket.len() - rest.len() + close + 1;
                remaining = &remaining[consumed..];
                continue;
            }
        }

        cleaned.push_str(&remaining[..open + 1]);
        remaining = &remaining[open + 1..];
    }

    cleaned.push_str(remaining);
    (cleaned, refs)
}

fn extract_raw_media_from_response(text: &str) -> (String, Vec<MediaRef>) {
    let mut refs = Vec::new();
    let mut cleaned = String::with_capacity(text.len());
    let mut index = 0usize;

    while index < text.len() {
        let remaining = &text[index..];
        if let Some((prefix_len, tag)) = parse_media_prefix(remaining) {
            let prev_char = text[..index].chars().next_back();
            if is_media_boundary(prev_char) {
                let after_prefix = &remaining[prefix_len..];
                if let Some((path, consumed, suffix)) = parse_raw_media_path(after_prefix) {
                    refs.push(MediaRef {
                        is_image: tag == "IMAGE" || MediaRef::detect_image(&path),
                        path,
                    });
                    cleaned.push_str(&suffix);
                    index += prefix_len + consumed;
                    continue;
                }
            }
        }

        if let Some(ch) = remaining.chars().next() {
            cleaned.push(ch);
            index += ch.len_utf8();
        } else {
            break;
        }
    }

    (cleaned, refs)
}

fn parse_media_prefix(input: &str) -> Option<(usize, &'static str)> {
    for (prefix, tag) in [("MEDIA:", "MEDIA"), ("IMAGE:", "IMAGE"), ("FILE:", "FILE")] {
        if input
            .get(..prefix.len())
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(prefix))
        {
            return Some((prefix.len(), tag));
        }
    }
    None
}

fn is_media_boundary(prev_char: Option<char>) -> bool {
    prev_char
        .is_none_or(|ch| ch.is_whitespace() || matches!(ch, '(' | '[' | '{' | '<' | '"' | '\''))
}

fn parse_raw_media_path(input: &str) -> Option<(String, usize, String)> {
    let mut chars = input.char_indices();
    let (_, first) = chars.next()?;

    if matches!(first, '"' | '\'') {
        let quote = first;
        let mut closing = None;
        for (idx, ch) in chars {
            if ch == quote {
                closing = Some(idx);
                break;
            }
        }
        let closing = closing?;
        let path = input[1..closing].trim().to_string();
        if path.is_empty() {
            return None;
        }
        return Some((path, closing + quote.len_utf8(), String::new()));
    }

    let end = input
        .char_indices()
        .find(|(_, ch)| ch.is_whitespace())
        .map(|(idx, _)| idx)
        .unwrap_or(input.len());
    if end == 0 {
        return None;
    }

    let token = &input[..end];
    let trimmed_end = token.trim_end_matches(['.', ',', ';', '!', '?']).len();
    let path = token[..trimmed_end].trim().to_string();
    if path.is_empty() {
        return None;
    }

    Some((path, end, token[trimmed_end..].to_string()))
}

fn normalize_media_cleaned_text(text: &str) -> String {
    text.replace("\n\n\n", "\n\n").trim().to_string()
}

fn dedupe_media_refs(refs: &mut Vec<MediaRef>) {
    let mut unique = Vec::with_capacity(refs.len());
    for media_ref in refs.drain(..) {
        if unique
            .iter()
            .any(|existing: &MediaRef| existing.path == media_ref.path)
        {
            continue;
        }
        unique.push(media_ref);
    }
    *refs = unique;
}

fn extract_local_files_from_response(text: &str) -> (String, Vec<MediaRef>) {
    let mut refs = Vec::new();
    let mut cleaned = text.to_string();
    let mut raw_matches = Vec::new();

    for capture in local_file_regex().captures_iter(text) {
        let Some(matched) = capture.get(0) else {
            continue;
        };
        if !is_media_boundary(text[..matched.start()].chars().next_back()) {
            continue;
        }
        if span_inside_code_block(text, matched.start()) {
            continue;
        }

        let raw = matched.as_str();
        let expanded = if let Some(rest) = raw.strip_prefix("~/") {
            match dirs::home_dir() {
                Some(home) => home.join(rest).to_string_lossy().to_string(),
                None => continue,
            }
        } else {
            raw.to_string()
        };

        if !std::fs::metadata(&expanded).is_ok_and(|metadata| metadata.is_file()) {
            continue;
        }

        refs.push(MediaRef {
            is_image: MediaRef::detect_image(&expanded),
            path: expanded,
        });
        raw_matches.push(raw.to_string());
    }

    for raw in raw_matches {
        cleaned = cleaned.replace(&raw, "");
    }

    (normalize_media_cleaned_text(&cleaned), refs)
}

fn local_file_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(
            r"(?ix)
            (?:~/|/)
            (?:[\w.\-]+/)*
            [\w.\-]+\.
            (?:png|jpe?g|gif|webp|svg|bmp|heic|heif|
               mp4|mov|avi|mkv|webm|3gp|
               ogg|opus|mp3|wav|m4a|aac|
               pdf|txt|md|csv|json|zip|docx?|xlsx?|pptx?)
            \b",
        )
        .expect("valid local file regex")
    })
}

fn span_inside_code_block(text: &str, position: usize) -> bool {
    fenced_code_spans(text)
        .into_iter()
        .chain(inline_code_spans(text))
        .any(|(start, end)| start <= position && position < end)
}

fn fenced_code_spans(text: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut search_start = 0usize;
    while let Some(open_rel) = text[search_start..].find("```") {
        let open = search_start + open_rel;
        let after_open = open + 3;
        let Some(close_rel) = text[after_open..].find("```") else {
            break;
        };
        let close = after_open + close_rel + 3;
        spans.push((open, close));
        search_start = close;
    }
    spans
}

fn inline_code_spans(text: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut current = None;
    for (index, ch) in text.char_indices() {
        if ch == '`' {
            if let Some(start) = current.take() {
                spans.push((start, index + ch.len_utf8()));
            } else {
                current = Some(index);
            }
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingshu_types::Platform;
    use std::str::FromStr;

    #[test]
    fn incoming_message_default_metadata() {
        let msg = IncomingMessage {
            platform: Platform::Cli,
            user_id: "user1".into(),
            channel_id: None,
            chat_type: ChatType::Dm,
            text: "hello".into(),
            thread_id: None,
            metadata: MessageMetadata::default(),
        };
        assert_eq!(msg.text, "hello");
        assert!(msg.metadata.message_id.is_none());
        assert!(msg.metadata.attachments.is_empty());
    }

    #[test]
    fn outgoing_message_construction() {
        let msg = OutgoingMessage {
            text: "response".into(),
            metadata: MessageMetadata {
                channel_id: Some("ch123".into()),
                ..Default::default()
            },
        };
        assert_eq!(msg.text, "response");
        assert_eq!(msg.metadata.channel_id.as_deref(), Some("ch123"));
    }

    #[test]
    fn attachment_kind_labels() {
        assert_eq!(MessageAttachmentKind::Image.label(), "image");
        assert_eq!(MessageAttachmentKind::Document.label(), "document");
        assert_eq!(MessageAttachmentKind::Other.label(), "attachment");
    }

    #[test]
    fn attachment_vision_source_prefers_local_path() {
        let attachment = MessageAttachment {
            local_path: Some("/tmp/cached.png".into()),
            url: Some("https://example.com/image.png".into()),
            ..Default::default()
        };
        assert_eq!(attachment.vision_source(), Some("/tmp/cached.png"));
    }

    #[test]
    fn attachment_vision_source_accepts_https_url() {
        let attachment = MessageAttachment {
            url: Some("https://example.com/image.png".into()),
            ..Default::default()
        };
        assert_eq!(
            attachment.vision_source(),
            Some("https://example.com/image.png")
        );
    }

    #[test]
    fn attachment_vision_source_rejects_opaque_scheme() {
        let attachment = MessageAttachment {
            url: Some("signal://attachment/abc123".into()),
            ..Default::default()
        };
        assert_eq!(attachment.vision_source(), None);
    }

    fn make_image_attachment(path: &str) -> MessageAttachment {
        MessageAttachment {
            kind: MessageAttachmentKind::Image,
            local_path: Some(path.to_string()),
            ..Default::default()
        }
    }

    #[test]
    fn image_block_none_when_no_attachments() {
        assert!(format_image_attachment_block(&[]).is_none());
    }

    #[test]
    fn image_block_none_when_no_image_attachments() {
        let attachments = vec![MessageAttachment {
            kind: MessageAttachmentKind::Document,
            local_path: Some("/tmp/report.pdf".into()),
            ..Default::default()
        }];
        assert!(format_image_attachment_block(&attachments).is_none());
    }

    #[test]
    fn image_block_contains_path_and_instructions() {
        let attachments = vec![make_image_attachment("/home/user/.lingshu/images/img.png")];
        let block = format_image_attachment_block(&attachments).expect("should return Some");
        assert!(block.contains("ATTACHED IMAGES"), "must contain marker");
        assert!(block.contains("vision_analyze"), "must name vision_analyze");
        assert!(
            block.contains("/home/user/.lingshu/images/img.png"),
            "must contain path"
        );
        assert!(
            block.contains("DO NOT use browser_vision"),
            "must warn against browser_vision"
        );
    }

    #[test]
    fn image_block_rejects_opaque_transport_attachment_urls() {
        let attachments = vec![MessageAttachment {
            kind: MessageAttachmentKind::Image,
            local_path: None,
            url: Some("signal://attachment/abc123".into()),
            ..Default::default()
        }];
        assert!(format_image_attachment_block(&attachments).is_none());
    }

    #[test]
    fn image_block_accepts_https_image_urls() {
        let attachments = vec![MessageAttachment {
            kind: MessageAttachmentKind::Image,
            url: Some("https://example.com/img.png".into()),
            ..Default::default()
        }];
        let block = format_image_attachment_block(&attachments).expect("some");
        assert!(block.contains("https://example.com/img.png"));
    }

    #[test]
    fn image_block_lists_multiple_paths() {
        let attachments = vec![
            make_image_attachment("/tmp/a.png"),
            make_image_attachment("/tmp/b.jpg"),
        ];
        let block = format_image_attachment_block(&attachments).expect("some");
        assert!(block.contains("/tmp/a.png"));
        assert!(block.contains("/tmp/b.jpg"));
        assert!(block.contains("2 image source(s)"));
    }

    #[test]
    fn image_block_excludes_document_attachments_from_block() {
        let attachments = vec![
            make_image_attachment("/tmp/photo.jpg"),
            MessageAttachment {
                kind: MessageAttachmentKind::Document,
                local_path: Some("/tmp/report.pdf".into()),
                ..Default::default()
            },
        ];
        let block = format_image_attachment_block(&attachments).expect("some");
        assert!(
            block.contains("/tmp/photo.jpg"),
            "image path must be in block"
        );
        assert!(
            !block.contains("/tmp/report.pdf"),
            "document must NOT appear in image block"
        );
        assert!(
            block.contains("1 image source(s)"),
            "count must be 1, not 2"
        );
    }

    #[test]
    fn image_block_handles_whatsapp_image_cache_path() {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
        let path = format!("{home}/.lingshu/image_cache/img_001.jpg");
        let attachments = vec![make_image_attachment(&path)];
        let block = format_image_attachment_block(&attachments).expect("some");
        assert!(
            block.contains(&path),
            "WhatsApp image_cache path must appear in block"
        );
        assert!(
            block.contains("vision_analyze"),
            "must instruct vision_analyze"
        );
    }

    #[test]
    fn image_block_handles_telegram_gateway_media_path() {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
        let path = format!("{home}/.lingshu/gateway_media/telegram/photo_001.jpg");
        let attachments = vec![make_image_attachment(&path)];
        let block = format_image_attachment_block(&attachments).expect("some");
        assert!(
            block.contains(&path),
            "Telegram gateway_media path must appear in block"
        );
        assert!(
            block.contains("vision_analyze"),
            "must instruct vision_analyze"
        );
    }

    #[test]
    fn extract_media_no_tags_returns_unchanged() {
        let text = "Hello, world!";
        let (cleaned, refs) = extract_media_from_response(text);
        assert_eq!(cleaned, text);
        assert!(refs.is_empty());
    }

    #[test]
    fn extract_media_single_image_tag() {
        let text = "Here is your chart: [IMAGE:/tmp/chart.png]\nEnjoy!";
        let (cleaned, refs) = extract_media_from_response(text);
        assert!(!cleaned.contains("[IMAGE:"), "tag should be stripped");
        assert!(cleaned.contains("Enjoy!"), "surrounding text must remain");
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].path, "/tmp/chart.png");
        assert!(refs[0].is_image);
    }

    #[test]
    fn extract_media_single_file_tag() {
        let text = "Report ready: [FILE:/tmp/report.pdf]";
        let (cleaned, refs) = extract_media_from_response(text);
        assert!(!cleaned.contains("[FILE:"), "tag should be stripped");
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].path, "/tmp/report.pdf");
        assert!(!refs[0].is_image, "pdf is not an image");
    }

    #[test]
    fn extract_media_multiple_tags() {
        let text = "[IMAGE:/tmp/a.png] and [MEDIA:/tmp/b.pdf]";
        let (cleaned, refs) = extract_media_from_response(text);
        assert_eq!(refs.len(), 2);
        assert!(refs[0].is_image);
        assert!(!refs[1].is_image);
        assert!(!cleaned.contains('['), "both tags stripped");
    }

    #[test]
    fn extract_media_case_insensitive_tags() {
        let text = "[image:/tmp/photo.jpg]";
        let (_, refs) = extract_media_from_response(text);
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].path, "/tmp/photo.jpg");
    }

    #[test]
    fn extract_media_raw_file_tag() {
        let text = "Send this now: MEDIA:/tmp/report.pdf";
        let (cleaned, refs) = extract_media_from_response(text);
        assert_eq!(cleaned, "Send this now:");
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].path, "/tmp/report.pdf");
        assert!(!refs[0].is_image);
    }

    #[test]
    fn extract_media_raw_quoted_image_tag_preserves_punctuation() {
        let text = "Attached IMAGE:\"/tmp/chart final.png\".";
        let (cleaned, refs) = extract_media_from_response(text);
        assert_eq!(cleaned, "Attached .");
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].path, "/tmp/chart final.png");
        assert!(refs[0].is_image);
    }

    #[test]
    fn response_text_after_media_extraction_omits_pure_media_messages() {
        let (cleaned, refs) = extract_media_from_response("MEDIA:/tmp/report.pdf");
        let text = response_text_after_media_extraction("MEDIA:/tmp/report.pdf", &cleaned, &refs);
        assert!(text.is_none());
        assert_eq!(refs.len(), 1);
    }

    #[cfg(not(windows))]
    #[test]
    fn extract_media_detects_existing_bare_local_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("report.pdf");
        std::fs::write(&path, b"lingshu").expect("write");
        let input = format!("Please send {}", path.display());

        let (cleaned, refs) = extract_media_from_response(&input);

        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].path, path.to_string_lossy());
        assert!(!refs[0].is_image);
        assert_eq!(cleaned, "Please send");
    }

    #[test]
    fn extract_media_handles_unicode_without_panicking() {
        let input = "User! (◕‿◕)★ I'm here and ready — how can I help?";
        let (cleaned, refs) = extract_media_from_response(input);
        assert_eq!(cleaned, input);
        assert!(refs.is_empty());
    }

    #[test]
    fn extract_media_handles_unicode_before_raw_tag() {
        let input = "User — here you go ★ MEDIA:/tmp/report.pdf";
        let (cleaned, refs) = extract_media_from_response(input);
        assert_eq!(cleaned, "User — here you go ★");
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].path, "/tmp/report.pdf");
    }

    #[test]
    fn extract_media_ignores_local_paths_inside_code_blocks() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("report.pdf");
        std::fs::write(&path, b"lingshu").expect("write");
        let input = format!("```sh\ncat {}\n```", path.display());

        let (cleaned, refs) = extract_media_from_response(&input);

        assert!(refs.is_empty());
        assert_eq!(cleaned, input);
    }

    #[test]
    fn detect_image_extensions() {
        assert!(MediaRef::detect_image("/tmp/a.png"));
        assert!(MediaRef::detect_image("/tmp/b.JPG"));
        assert!(MediaRef::detect_image("/tmp/c.webp"));
        assert!(!MediaRef::detect_image("/tmp/d.pdf"));
        assert!(!MediaRef::detect_image("/tmp/e.txt"));
    }

    #[test]
    fn detect_audio_extensions() {
        assert!(MediaRef::detect_audio("/tmp/reply.ogg"));
        assert!(MediaRef::detect_audio("/tmp/reply.mp3"));
        assert!(!MediaRef::detect_audio("/tmp/reply.png"));
    }

    #[test]
    fn platform_from_str_valid() {
        assert_eq!(Platform::from_str("cli").unwrap(), Platform::Cli);
        assert_eq!(Platform::from_str("feishu").unwrap(), Platform::Feishu);
        assert_eq!(Platform::from_str("wecom").unwrap(), Platform::Wecom);
        assert_eq!(Platform::from_str("email").unwrap(), Platform::Email);
        assert_eq!(Platform::from_str("dingtalk").unwrap(), Platform::DingTalk);
        assert_eq!(Platform::from_str("webhook").unwrap(), Platform::Webhook);
        assert_eq!(Platform::from_str("api").unwrap(), Platform::Api);
        assert_eq!(Platform::from_str("api_server").unwrap(), Platform::Api);
        assert_eq!(Platform::from_str("homeassistant").unwrap(), Platform::HomeAssistant);
        assert_eq!(Platform::from_str("home_assistant").unwrap(), Platform::HomeAssistant);
        assert_eq!(Platform::from_str("acp").unwrap(), Platform::Acp);
        assert_eq!(Platform::from_str("weixin").unwrap(), Platform::Weixin);
        assert_eq!(Platform::from_str("cron").unwrap(), Platform::Cron);
    }

    #[test]
    fn platform_from_str_case_insensitive() {
        assert_eq!(Platform::from_str("FEISHU").unwrap(), Platform::Feishu);
        assert_eq!(Platform::from_str("FeiShu").unwrap(), Platform::Feishu);
        assert_eq!(Platform::from_str(" CLI ").unwrap(), Platform::Cli);
    }

    #[test]
    fn platform_from_str_invalid() {
        assert!(Platform::from_str("telegram").is_err());
        assert!(Platform::from_str("discord").is_err());
        assert!(Platform::from_str("slack").is_err());
        assert!(Platform::from_str("unknown").is_err());
    }

    #[test]
    fn platform_env_prefix_returns_correct_prefixes() {
        assert_eq!(platform_env_prefix(Platform::Email), Some("EMAIL"));
        assert_eq!(platform_env_prefix(Platform::DingTalk), Some("DINGTALK"));
        assert_eq!(platform_env_prefix(Platform::Feishu), Some("FEISHU"));
        assert_eq!(platform_env_prefix(Platform::Wecom), Some("WECOM"));
        assert_eq!(platform_env_prefix(Platform::HomeAssistant), Some("HA"));
        assert_eq!(platform_env_prefix(Platform::Weixin), Some("WEIXIN"));
    }

    #[test]
    fn platform_env_prefix_returns_none_for_internal_platforms() {
        assert_eq!(platform_env_prefix(Platform::Webhook), None);
        assert_eq!(platform_env_prefix(Platform::Api), None);
        assert_eq!(platform_env_prefix(Platform::Cli), None);
        assert_eq!(platform_env_prefix(Platform::Acp), None);
        assert_eq!(platform_env_prefix(Platform::Cron), None);
    }

    #[test]
    fn is_numeric_id_positive() {
        assert!(is_numeric_id("123"));
        assert!(is_numeric_id("+456"));
    }

    #[test]
    fn is_numeric_id_negative() {
        assert!(is_numeric_id("-789"));
    }

    #[test]
    fn is_numeric_id_non_numeric() {
        assert!(!is_numeric_id("abc"));
        assert!(!is_numeric_id("123abc"));
        assert!(!is_numeric_id(""));
    }

    #[test]
    fn is_numeric_id_empty() {
        assert!(!is_numeric_id(""));
        assert!(!is_numeric_id("   "));
    }

    #[test]
    fn looks_like_named_target_hash() {
        assert!(looks_like_named_target("#general"));
    }

    #[test]
    fn looks_like_named_target_slash() {
        assert!(looks_like_named_target("work/project"));
    }

    #[test]
    fn looks_like_named_target_parentheses() {
        assert!(looks_like_named_target("project (beta)"));
    }

    #[test]
    fn looks_like_named_target_spaces() {
        assert!(looks_like_named_target("my channel"));
    }

    #[test]
    fn looks_like_named_target_numeric() {
        assert!(!looks_like_named_target("123"));
        assert!(!looks_like_named_target("-100"));
    }

    #[test]
    fn parse_numeric_thread_target_simple_id() {
        let target = parse_numeric_thread_target("123");
        assert_eq!(target, Some(ResolvedTarget { channel_id: "123".into(), thread_id: None }));
    }

    #[test]
    fn parse_numeric_thread_target_positive_id() {
        let target = parse_numeric_thread_target("+456");
        assert_eq!(target, Some(ResolvedTarget { channel_id: "+456".into(), thread_id: None }));
    }

    #[test]
    fn parse_numeric_thread_target_with_thread() {
        let target = parse_numeric_thread_target("123:45");
        assert_eq!(target, Some(ResolvedTarget { channel_id: "123".into(), thread_id: Some("45".into()) }));
    }

    #[test]
    fn parse_numeric_thread_target_empty() {
        let target = parse_numeric_thread_target("");
        assert_eq!(target, None);
    }

    #[test]
    fn parse_numeric_thread_target_non_numeric() {
        let target = parse_numeric_thread_target("abc");
        assert_eq!(target, None);
    }

    #[test]
    fn parse_prefixed_thread_target_simple() {
        let target = parse_prefixed_thread_target("oc_12345", &["oc_"]);
        assert_eq!(target, Some(ResolvedTarget { channel_id: "oc_12345".into(), thread_id: None }));
    }

    #[test]
    fn parse_prefixed_thread_target_with_thread() {
        let target = parse_prefixed_thread_target("oc_12345:thread1", &["oc_"]);
        assert_eq!(target, Some(ResolvedTarget { channel_id: "oc_12345".into(), thread_id: Some("thread1".into()) }));
    }

    #[test]
    fn parse_prefixed_thread_target_no_prefix_match() {
        let target = parse_prefixed_thread_target("abc123", &["oc_"]);
        assert_eq!(target, None);
    }

    #[test]
    fn parse_prefixed_thread_target_named_target() {
        let target = parse_prefixed_thread_target("#general", &["oc_"]);
        assert_eq!(target, None);
    }
}