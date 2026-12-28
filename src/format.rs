use yugutou_music_core::{LyricSource, PlayMode};

/// Formats seconds as `MM:SS` or `H:MM:SS`.
pub fn format_duration(total_secs: u64) -> String {
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    if hours > 0 {
        format!("{hours}:{mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

/// Formats byte sizes in human-readable units.
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

/// Human-readable Chinese label for playback mode.
pub const fn play_mode_label(mode: PlayMode) -> &'static str {
    match mode {
        PlayMode::LoopAll => "列表循环",
        PlayMode::Sequential => "顺序播放",
        PlayMode::LoopOne => "单曲循环",
        PlayMode::Shuffle => "随机播放",
    }
}

/// Human-readable Chinese label for lyric source.
pub const fn lyric_source_label(source: &LyricSource) -> &'static str {
    match source {
        LyricSource::BiliSubtitle { ai: false, .. } => "B站 CC 字幕",
        LyricSource::BiliSubtitle { ai: true, .. } => "B站 AI 字幕",
        LyricSource::Lrclib { .. } => "LRCLIB",
    }
}
