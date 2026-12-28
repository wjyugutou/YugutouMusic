/// APM风格的智能歌曲标题清理器，适用于Bilibili音乐视频和VTuber歌唱剪辑.
///
/// Examples:
/// - `【Hi-Res】YOASOBI - 《夜に駆ける》Official MV` -> `夜に駆ける`
/// - `【翻唱】打上花火 (Cover by XXX) [4K]` -> `打上花火`
/// - `周杰伦 - 晴天（无损音质）` -> `周杰伦 - 晴天`
/// - `《原神》主题曲 - 轻涟` -> `轻涟`
pub fn clean_song_title(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    // 1. If the title contains explicit Chinese book-title marks `《...》` that denote the song
    //    itself (not a work/franchise qualifier like `《原神》主题曲`), prefer the inner song name.
    if let Some(book) = extract_book_title(trimmed)
        && book.chars().count() >= 2
    {
        return book.to_owned();
    }

    // 2. Strip leading work/franchise prefix like `《原神》主题曲 - ` or `电影《你的名字》插曲 `
    //    when meaningful title text remains afterward.
    let working = strip_work_qualifier_prefix(trimmed).unwrap_or(trimmed);

    // 3. Strip paired decorative brackets: 【...】, [...], (...), （...）
    let mut result = strip_bracket_pairs(working, '【', '】');
    result = strip_bracket_pairs(&result, '[', ']');
    result = strip_bracket_pairs(&result, '（', '）');
    result = strip_bracket_pairs(&result, '(', ')');

    // 4. Strip common trailing music/video tags.
    result = strip_common_tags(&result);

    let cleaned = collapse_spaces(&result)
        .trim_matches(|c: char| matches!(c, '-' | '/' | '|' | '｜' | '·' | ' ' | '\t'))
        .to_owned();

    if cleaned.is_empty() {
        trimmed.to_owned()
    } else {
        cleaned
    }
}

const NOISE_TAGS: &[&str] = &[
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
];

const WORK_SUFFIX_QUALIFIERS: &[&str] = &[
    "主题曲",
    "插曲",
    "片尾曲",
    "片头曲",
    "印象曲",
    "宣传曲",
    "角色歌",
    "概念曲",
    "推广曲",
    "同人曲",
    "OST",
    "OP",
    "ED",
    "电影",
    "动画",
    "游戏",
];

const WORK_PREFIX_QUALIFIERS: &[&str] = &["电影", "动画", "游戏", "番剧", "剧场版"];

fn strip_common_tags(input: &str) -> String {
    let mut result = input.to_owned();
    for tag in NOISE_TAGS {
        result = strip_case_insensitive_token(&result, tag);
    }
    result
}

fn strip_only_noise(input: &str) -> String {
    let mut result = strip_bracket_pairs(input, '【', '】');
    result = strip_bracket_pairs(&result, '[', ']');
    result = strip_bracket_pairs(&result, '（', '）');
    result = strip_bracket_pairs(&result, '(', ')');
    result = strip_common_tags(&result);
    collapse_spaces(&result)
        .trim_matches(|c: char| {
            matches!(
                c,
                '-' | '/' | '|' | '｜' | '·' | ':' | '：' | ' ' | '\t'
            )
        })
        .to_owned()
}

/// Checks if `s` starts with `qualifier` (ASCII case-insensitive with ASCII alphanumeric
/// boundary check for ASCII qualifiers) and returns the remaining slice after the match.
fn strip_leading_qualifier<'a>(s: &'a str, qualifier: &str) -> Option<&'a str> {
    if qualifier.is_ascii() {
        let sb = s.as_bytes();
        let qb = qualifier.as_bytes();
        if sb.len() < qb.len() || !sb[..qb.len()].eq_ignore_ascii_case(qb) {
            return None;
        }
        // Ensure the match doesn't split an ASCII word (e.g. "OP" must not match "Official").
        if sb.get(qb.len()).is_some_and(u8::is_ascii_alphanumeric) {
            return None;
        }
        Some(&s[qb.len()..])
    } else {
        s.strip_prefix(qualifier)
    }
}

fn has_work_suffix_qualifier(after: &str) -> Option<&str> {
    let trimmed = after.trim_start_matches(|c: char| {
        c.is_whitespace() || matches!(c, '·' | ':' | '：' | '/' | '的')
    });
    for q in WORK_SUFFIX_QUALIFIERS {
        if let Some(rest) = strip_leading_qualifier(trimmed, q) {
            return Some(rest);
        }
    }
    None
}

fn has_work_prefix_qualifier(before: &str) -> bool {
    let trimmed = before.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '·' | ':' | '：'));
    WORK_PREFIX_QUALIFIERS.iter().any(|q| trimmed.ends_with(q))
}

fn extract_book_title(s: &str) -> Option<&str> {
    let open_len = '《'.len_utf8();
    let close_len = '》'.len_utf8();
    let mut offset = 0usize;

    while let Some(rel_start) = s[offset..].find('《') {
        let start = offset + rel_start;
        let inner_start = start + open_len;
        let Some(rel_end) = s[inner_start..].find('》') else {
            break;
        };
        let end = inner_start + rel_end;
        let after_idx = end + close_len;
        let before = &s[..start];
        let inner = s[inner_start..end].trim();
        let after = &s[after_idx..];

        offset = after_idx;

        if inner.is_empty() {
            continue;
        }

        // Skip if modified by work/franchise qualifiers immediately before or after `《...》`.
        if has_work_prefix_qualifier(before) || has_work_suffix_qualifier(after).is_some() {
            continue;
        }

        // Skip if `《...》` appears as a leading prefix tag followed by another substantive title
        // (e.g. `《原神》轻涟` or `《专辑名》- 歌名`).
        let before_clean = strip_only_noise(before);
        if before_clean.is_empty() {
            let after_clean = strip_only_noise(after);
            if !after_clean.is_empty() {
                continue;
            }
        }

        return Some(inner);
    }

    None
}

/// If the title starts with a work/franchise qualifier like `《原神》主题曲 - 轻涟` or
/// `电影《你的名字》插曲 前前前世`, strips that prefix and returns the remainder when non-empty.
fn strip_work_qualifier_prefix(s: &str) -> Option<&str> {
    let open_len = '《'.len_utf8();
    let close_len = '》'.len_utf8();
    let start = s.find('《')?;
    let before = &s[..start];
    let before_without_brackets = strip_only_noise(before);

    let has_prefix_qual = has_work_prefix_qualifier(before);
    // Only strip when `《...》` is at the start (optionally preceded by decorative brackets or a work prefix qualifier).
    let before_is_only_prefix_qual = before_without_brackets.is_empty()
        || WORK_PREFIX_QUALIFIERS
            .iter()
            .any(|q| before_without_brackets == *q);
    if !before_is_only_prefix_qual {
        return None;
    }

    let inner_start = start + open_len;
    let rel_end = s[inner_start..].find('》')?;
    let after = &s[inner_start + rel_end + close_len..];

    let rest_after_qual = if let Some(mut rest) = has_work_suffix_qualifier(after) {
        // Consume chained qualifiers (e.g. `《某作品》动画主题曲`).
        while let Some(next) = has_work_suffix_qualifier(rest) {
            rest = next;
        }
        rest
    } else if has_prefix_qual {
        after
    } else {
        return None;
    };

    let candidate = rest_after_qual.trim_start_matches(|c: char| {
        c.is_whitespace() || matches!(c, '-' | '–' | '—' | '－' | '/' | '|' | '｜' | ':' | '：' | '·')
    });

    if strip_only_noise(candidate).is_empty() {
        None
    } else {
        Some(candidate)
    }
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
    if token.is_empty() {
        return input.to_owned();
    }
    if !token.is_ascii() {
        return input.replace(token, "");
    }

    // Scan directly on raw UTF-8 bytes with `eq_ignore_ascii_case`.
    // Because `token` is pure ASCII (bytes < 0x80), any matching byte span in valid UTF-8
    // is guaranteed to begin and end on UTF-8 char boundaries without calling `to_lowercase()`.
    let bytes = input.as_bytes();
    let tok_bytes = token.as_bytes();
    let tok_len = tok_bytes.len();
    if bytes.len() < tok_len {
        return input.to_owned();
    }

    let mut out = String::with_capacity(input.len());
    let mut last_copied = 0usize;
    let mut i = 0usize;
    let mut matched_any = false;

    while i + tok_len <= bytes.len() {
        if bytes[i..i + tok_len].eq_ignore_ascii_case(tok_bytes) {
            let left_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            let right_ok =
                i + tok_len == bytes.len() || !bytes[i + tok_len].is_ascii_alphanumeric();
            if left_ok && right_ok {
                out.push_str(&input[last_copied..i]);
                i += tok_len;
                last_copied = i;
                matched_any = true;
                continue;
            }
        }
        i += 1;
    }

    if !matched_any {
        return input.to_owned();
    }

    out.push_str(&input[last_copied..]);
    out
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
        assert_eq!(clean_song_title("《孤勇者》Official MV"), "孤勇者");
    }

    #[test]
    fn does_not_extract_work_title_as_song_name() {
        assert_eq!(clean_song_title("《原神》主题曲 - 轻涟"), "轻涟");
        assert_eq!(clean_song_title("《原神》主题曲《轻涟》"), "轻涟");
        assert_eq!(clean_song_title("电影《你的名字》插曲 前前前世"), "前前前世");
        assert_eq!(clean_song_title("动画《葬送的芙莉莲》ED - Anytime Anywhere"), "Anytime Anywhere");
        assert_eq!(clean_song_title("《鬼灭之刃》OP 红莲华"), "红莲华");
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
    fn respects_ascii_word_boundaries_and_unicode_safety() {
        assert_eq!(clean_song_title("MVP - Best Song"), "MVP - Best Song");
        assert_eq!(clean_song_title("PVZ Grasswalk"), "PVZ Grasswalk");
        assert_eq!(clean_song_title("Song MV"), "Song");
        assert_eq!(clean_song_title("Song_MV"), "Song_");
        assert_eq!(clean_song_title("夜に駆けるMV"), "夜に駆ける");
        // Turkish dotted capital I (`İ`) expands byte length under `to_lowercase()`;
        // direct ASCII byte scanning must remain UTF-8 safe.
        assert_eq!(clean_song_title("İstanbul Song MV"), "İstanbul Song");
    }

    #[test]
    fn falls_back_to_raw_when_only_brackets() {
        assert_eq!(clean_song_title("【纯音乐】"), "【纯音乐】");
    }
}
