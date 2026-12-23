/// APM-style smart song title cleaner for Bilibili music videos & VTuber singing cuts.
///
/// Examples:
/// - `【Hi-Res】YOASOBI - 《夜に駆ける》Official MV` -> `夜に駆ける`
/// - `【翻唱】打上花火 (Cover by XXX) [4K]` -> `打上花火`
/// - `周杰伦 - 晴天（无损音质）` -> `周杰伦 - 晴天`
pub fn clean_song_title(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    // 1. If the title contains explicit Chinese book-title marks `《...》` and surrounding noise,
    //    prefer the inner song name when it is meaningful.
    if let Some(book) = extract_book_title(trimmed)
        && book.chars().count() >= 2
    {
        return book.to_owned();
    }

    // 2. Strip paired decorative brackets: 【...】, [...], (...), （...）
    let mut result = strip_bracket_pairs(trimmed, '【', '】');
    result = strip_bracket_pairs(&result, '[', ']');
    result = strip_bracket_pairs(&result, '（', '）');
    result = strip_bracket_pairs(&result, '(', ')');

    // 3. Strip common trailing music/video tags.
    for tag in [
        "Official Music Video",
        "Official MV",
        "Official Audio",
        "Music Video",
        "Lyric Video",
        "4K 60FPS",
        "Hi-Res",
        "FLAC",
        "MV",
        "PV",
        "完整版",
        "纯享版",
        "无损音质",
        "高音质",
    ] {
        result = strip_case_insensitive_token(&result, tag);
    }

    let cleaned = collapse_spaces(&result)
        .trim_matches(|c: char| matches!(c, '-' | '/' | '|' | '｜' | '·' | ' ' | '\t'))
        .to_owned();

    if cleaned.is_empty() {
        trimmed.to_owned()
    } else {
        cleaned
    }
}

fn extract_book_title(s: &str) -> Option<&str> {
    let start = s.find('《')?;
    let rest = &s[start + '《'.len_utf8()..];
    let end = rest.find('》')?;
    let inner = rest[..end].trim();
    if inner.is_empty() { None } else { Some(inner) }
}

fn strip_bracket_pairs(input: &str, open: char, close: char) -> String {
    let mut out = String::with_capacity(input.len());
    let mut depth = 0usize;
    for ch in input.chars() {
        if ch == open {
            depth += 1;
        } else if ch == close && depth > 0 {
            depth -= 1;
        } else if depth == 0 {
            out.push(ch);
        }
    }
    out
}

fn strip_case_insensitive_token(input: &str, token: &str) -> String {
    let lower_in = input.to_lowercase();
    let lower_tok = token.to_lowercase();
    if !lower_in.contains(&lower_tok) {
        return input.to_owned();
    }
    // Only strip ASCII tags safely on char boundaries; for CJK tags direct replace works.
    if token.is_ascii() {
        let mut out = String::with_capacity(input.len());
        let mut rest = input;
        while let Some(pos) = rest.to_lowercase().find(&lower_tok) {
            // Ensure byte offsets align (true when prefix has matching UTF-8 byte lengths in lowercase;
            // fall back safely if not).
            if rest.is_char_boundary(pos) && rest.is_char_boundary(pos + token.len()) {
                out.push_str(&rest[..pos]);
                rest = &rest[pos + token.len()..];
            } else {
                return input.to_owned();
            }
        }
        out.push_str(rest);
        out
    } else {
        input.replace(token, "")
    }
}

fn collapse_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_book_marked_song_title() {
        assert_eq!(
            clean_song_title("【Hi-Res】YOASOBI - 《夜に駆ける》Official MV"),
            "夜に駆ける"
        );
    }

    #[test]
    fn strips_brackets_and_quality_tags() {
        assert_eq!(
            clean_song_title("【翻唱】打上花火 (Cover by Test) [4K]"),
            "打上花火"
        );
        assert_eq!(
            clean_song_title("周杰伦 - 晴天（无损音质）"),
            "周杰伦 - 晴天"
        );
    }

    #[test]
    fn falls_back_to_raw_when_only_brackets() {
        assert_eq!(clean_song_title("【纯音乐】"), "【纯音乐】");
    }
}
