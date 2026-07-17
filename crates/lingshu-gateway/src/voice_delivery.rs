use lingshu_types::Platform;

fn ffmpeg_binary() -> Option<String> {
    for candidate in ["ffmpeg", "/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg"] {
        if let Ok(path) = which::which(candidate) {
            return Some(path.to_string_lossy().into_owned());
        }
        let path = std::path::Path::new(candidate);
        if path.is_file() {
            return Some(path.to_string_lossy().into_owned());
        }
    }
    None
}

pub(crate) fn voice_delivery_doctor(platform: Platform) -> String {
    let ffmpeg = if ffmpeg_binary().is_some() {
        "available"
    } else {
        "missing"
    };
    format!(
        "Voice delivery doctor\nPlatform: {platform}\nNative voice-note optimization: not implemented for this platform\nffmpeg: {ffmpeg}\nLingshu will still send audio replies when the adapter supports audio attachments."
    )
}
