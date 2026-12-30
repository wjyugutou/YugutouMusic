/// APM风格的智能歌曲标题清理器，适用于Bilibili音乐视频和VTuber歌唱剪辑.
///
/// 示例：
/// - `【Hi-Res】YOASOBI - 《夜に駆ける》Official MV` -> `夜に駆ける`
/// - `【翻唱】打上花火 (Cover by XXX) [4K]` -> `打上花火`
/// - `周杰伦 - 晴天（无损音质）` -> `周杰伦 - 晴天`
/// - `《原神》主题曲 - 轻涟` -> `轻涟`
pub fn clean_song_title(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    // 1. 若标题包含明确指代歌曲本身的中文书名号 `《...》`（而非
    //    `《原神》主题曲` 这类作品/系列限定词），优先提取其中的歌名。
    if let Some(book) = extract_book_title(trimmed)
        && book.chars().count() >= 2
    {
        return book.to_owned();
    }

    // 2. 若去除后仍有有效标题文本，则剥离诸如 `《原神》主题曲 - ` 或
    //    `电影《你的名字》插曲 ` 等前置作品/系列限定前缀。
    let working = strip_work_qualifier_prefix(trimmed).unwrap_or(trimmed);

    // 3. 剥离成对装饰性括号：【...】、[...]、(...)、（...）
    let mut result = strip_bracket_pairs(working, '【', '】');
    result = strip_bracket_pairs(&result, '[', ']');
    result = strip_bracket_pairs(&result, '（', '）');
    result = strip_bracket_pairs(&result, '(', ')');

    // 4. 剥离常见尾部音乐/视频标签。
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

/// 检查 `s` 是否以 `qualifier` 开头（对 ASCII 限定词忽略大小写并校验 ASCII
/// 字母数字边界），匹配时返回其后的剩余切片。
fn strip_leading_qualifier<'a>(s: &'a str, qualifier: &str) -> Option<&'a str> {
    if qualifier.is_ascii() {
        let sb = s.as_bytes();
        let qb = qualifier.as_bytes();
        if sb.len() < qb.len() || !sb[..qb.len()].eq_ignore_ascii_case(qb) {
            return None;
        }
        // 确保不会截断 ASCII 单词（例如 "OP" 不应匹配 "Official"）。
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

        // 若 `《...》` 紧邻前后存在作品/系列限定词，则跳过。
        if has_work_prefix_qualifier(before) || has_work_suffix_qualifier(after).is_some() {
            continue;
        }

        // 若 `《...》` 作为前置标签出现且后方紧跟实质标题
        // （如 `《原神》轻涟` 或 `《专辑名》- 歌名`），则跳过。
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

/// 若标题以作品/系列限定词开头（如 `《原神》主题曲 - 轻涟` 或
/// `电影《你的名字》插曲 前前前世`），则剥离该前缀并在剩余内容非空时返回。
fn strip_work_qualifier_prefix(s: &str) -> Option<&str> {
    let open_len = '《'.len_utf8();
    let close_len = '》'.len_utf8();
    let start = s.find('《')?;
    let before = &s[..start];
    let before_without_brackets = strip_only_noise(before);

    let has_prefix_qual = has_work_prefix_qualifier(before);
    // 仅当 `《...》` 位于开头（前方可有装饰性括号或作品前缀限定词）时才剥离。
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
        // 连续消耗多个级联限定词（如 `《某作品》动画主题曲`）。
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

    // 直接在原始 UTF-8 字节上用 `eq_ignore_ascii_case` 扫描。
    // 因 `token` 为纯 ASCII（字节 < 0x80），合法 UTF-8 中任意匹配区间
    // 必然起止于 UTF-8 字符边界，无需调用 `to_lowercase()`。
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
        // 土耳其语带点大写 I（`İ`）经 `to_lowercase()` 后会改变字节长度；
        // 直接按 ASCII 字节扫描必须保持 UTF-8 安全。
        assert_eq!(clean_song_title("İstanbul Song MV"), "İstanbul Song");
    }

    #[test]
    fn falls_back_to_raw_when_only_brackets() {
        assert_eq!(clean_song_title("【纯音乐】"), "【纯音乐】");
    }
}
