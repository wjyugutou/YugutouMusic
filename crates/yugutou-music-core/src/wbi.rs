use md5::{Digest, Md5};

/// 修复了Bilibili Web API使用的WBI混入置换表.
const MIXIN_KEY_ENC_TAB: [usize; 64] = [
    46, 47, 18, 2, 53, 8, 23, 32, 15, 50, 10, 31, 58, 3, 45, 35, 27, 43, 5, 49, 33, 9, 42, 19, 29,
    28, 14, 39, 12, 38, 41, 13, 37, 48, 7, 16, 24, 55, 40, 61, 26, 17, 0, 1, 60, 51, 30, 4, 22, 25,
    54, 21, 56, 59, 6, 63, 57, 62, 11, 36, 20, 34, 44, 52,
];

/// Extracts the filename stem (before `.png` / extension) from a Bilibili WBI image URL.
pub fn extract_key_from_url(url: &str) -> String {
    let last = url.rsplit('/').next().unwrap_or(url);
    last.split('.').next().unwrap_or(last).to_owned()
}

/// Computes the 32-character WBI `mixin_key` from `img_key` and `sub_key`.
pub fn mixin_key(img_key: &str, sub_key: &str) -> String {
    let combined = format!("{img_key}{sub_key}");
    let bytes = combined.as_bytes();
    MIXIN_KEY_ENC_TAB
        .iter()
        .filter_map(|&idx| bytes.get(idx).map(|&b| b as char))
        .take(32)
        .collect()
}

/// RFC 3986 percent-encoding matching Bilibili's JS `encodeURIComponent` behavior
/// (spaces become `%20`, unreserved chars `A-Za-z0-9-_.~` stay literal).
fn encode_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{byte:02X}"));
            }
        }
    }
    out
}

/// Signs query parameters with Bilibili WBI (`wts` + `w_rid`).
///
/// Returns the final URL-encoded query string ready to append after `?`.
pub fn sign_query(params: &[(&str, String)], mixin_key: &str, wts: u64) -> String {
    let mut pairs: Vec<(String, String)> = params
        .iter()
        .map(|(k, v)| {
            let cleaned: String = v
                .chars()
                .filter(|c| !matches!(c, '!' | '\'' | '(' | ')' | '*'))
                .collect();
            ((*k).to_owned(), cleaned)
        })
        .collect();
    pairs.push(("wts".to_owned(), wts.to_string()));
    pairs.sort_by(|a, b| a.0.cmp(&b.0));

    let query = pairs
        .iter()
        .map(|(k, v)| format!("{}={}", encode_component(k), encode_component(v)))
        .collect::<Vec<_>>()
        .join("&");

    let mut hasher = Md5::new();
    hasher.update(query.as_bytes());
    hasher.update(mixin_key.as_bytes());
    let w_rid = hex::encode(hasher.finalize());

    format!("{query}&w_rid={w_rid}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_key_from_nav_urls() {
        assert_eq!(
            extract_key_from_url(
                "https://i0.hdslb.com/bfs/wbi/7cd084941338484aae1ad9425b84077c.png"
            ),
            "7cd084941338484aae1ad9425b84077c"
        );
    }

    #[test]
    fn computes_known_wbi_mixin_key() {
        let img = "7cd084941338484aae1ad9425b84077c";
        let sub = "4932caff0ff746eab6f01bf08b70ac45";
        assert_eq!(mixin_key(img, sub), "ea1db124af3c7062474693fa704f4ff8");
    }

    #[test]
    fn signs_params_deterministically_and_strips_special_chars() {
        let key = "ea1db124af3c7062474693fa704f4ff8";
        let signed = sign_query(
            &[
                ("foo", "114".into()),
                ("bar", "514".into()),
                ("baz", "1919810!*()".into()),
            ],
            key,
            1702204169,
        );
        assert!(signed.starts_with("bar=514&baz=1919810&foo=114&wts=1702204169&w_rid="));
        let rid = signed.rsplit('=').next().unwrap();
        assert_eq!(rid.len(), 32);
    }
}
