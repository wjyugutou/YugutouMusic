//! Executable architectural & hot-path guardrails for YugutouMusic (NSH 0.11 Mixed).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("ext/ directory")
        .parent()
        .expect("workspace root directory")
        .to_path_buf()
}

fn collect_files_with_exts(dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
    if !dir.exists() {
        return;
    }
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()));
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files_with_exts(&path, exts, out);
        } else if let Some(ext) = path.extension().and_then(|s| s.to_str())
            && exts.contains(&ext)
        {
            out.push(path);
        }
    }
}

fn rel_unix(path: &Path) -> String {
    path.strip_prefix(repo_root())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

#[test]
fn core_crate_has_zero_ui_deps_or_default_tokio_rt() {
    let root = repo_root();
    let core_toml = fs::read_to_string(root.join("crates/yugutou-music-core/Cargo.toml")).unwrap();

    assert!(
        !core_toml.contains("nsh"),
        "yugutou-music-core/Cargo.toml must not depend on NSH UI crates"
    );

    let prod_section = core_toml
        .split("[dev-dependencies]")
        .next()
        .expect("Cargo.toml section split");
    assert!(
        !prod_section.contains("\"rt\"")
            && !prod_section.contains("\"rt-multi-thread\"")
            && !prod_section.contains("\"full\""),
        "yugutou-music-core [dependencies] must not enable tokio/rt by default"
    );

    let core_lib = fs::read_to_string(root.join("crates/yugutou-music-core/src/lib.rs")).unwrap();
    let lines: Vec<&str> = core_lib.lines().collect();
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("pub mod ") {
            assert_eq!(
                trimmed, "pub mod updater_http;",
                "only feature-gated `updater_http` may be `pub mod` in core/src/lib.rs"
            );
            let prev = idx
                .checked_sub(1)
                .and_then(|i| lines.get(i))
                .copied()
                .unwrap_or("");
            assert!(
                prev.contains("feature = \"updater-transport\""),
                "`pub mod updater_http;` must stay gated under `updater-transport`"
            );
        }
    }

    let mut core_rs = Vec::new();
    collect_files_with_exts(&root.join("crates/yugutou-music-core/src"), &["rs"], &mut core_rs);
    for file in core_rs {
        let content = fs::read_to_string(&file).unwrap();
        let non_comment: String = content
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !non_comment.contains("nsh_core")
                && !non_comment.contains("nsh_base")
                && !non_comment.contains("nsh_platform"),
            "core file {} must not reference NSH crates",
            rel_unix(&file)
        );
    }
}

#[test]
fn native_crate_enables_updater_transport_only_on_windows_and_linux() {
    let root = repo_root();
    let native_toml =
        fs::read_to_string(root.join("ext/yugutou-music-native/Cargo.toml")).unwrap();

    let target_header =
        "[target.'cfg(any(target_os = \"windows\", target_os = \"linux\"))'.dependencies]";
    let (before_target, after_target) = native_toml.split_once(target_header).expect(
        "ext/yugutou-music-native/Cargo.toml must gate updater-transport under Windows/Linux target",
    );

    assert!(
        !before_target.contains("updater-transport"),
        "updater-transport must not be enabled unconditionally in ext/yugutou-music-native/Cargo.toml"
    );
    assert!(
        after_target.contains("updater-transport"),
        "Windows/Linux target dependencies must enable yugutou-music-core/updater-transport"
    );
}

#[test]
fn workspace_forbids_mod_rs() {
    let root = repo_root();
    let mut all_rs = Vec::new();
    collect_files_with_exts(&root.join("crates/yugutou-music-core/src"), &["rs"], &mut all_rs);
    collect_files_with_exts(&root.join("ext/yugutou-music-native/src"), &["rs"], &mut all_rs);

    for file in all_rs {
        assert_ne!(
            file.file_name().and_then(|s| s.to_str()),
            Some("mod.rs"),
            "use Rust 2018 module layout instead of {}",
            rel_unix(&file)
        );
    }
}

const CAR_FORBIDDEN_TOKENS: [&str; 6] = [
    "<Input",
    "TextInput",
    "Animated",
    "AnimatedValue",
    "Animation",
    ".loop(",
];

fn assert_no_forbidden_tokens(rel: &str, content: &str, tokens: &[&str]) {
    for forbidden in tokens {
        assert!(
            !content.contains(forbidden),
            "car driving safety ({rel}) must forbid `{forbidden}`"
        );
    }
}

fn is_jsx_tag_boundary(next: Option<&u8>) -> bool {
    next.is_none_or(|b| b.is_ascii_whitespace() || *b == b'/' || *b == b'>')
}

fn contains_jsx_tag(line: &str, tag_name: &str) -> bool {
    let pattern = format!("<{tag_name}");
    let bytes = line.as_bytes();
    let mut pos = 0;
    while let Some(rel_idx) = line[pos..].find(&pattern) {
        let after = pos + rel_idx + pattern.len();
        if is_jsx_tag_boundary(bytes.get(after)) {
            return true;
        }
        pos = after;
    }
    false
}

fn extract_jsx_tags<'a>(content: &'a str, tag_name: &str) -> Vec<&'a str> {
    let pattern = format!("<{tag_name}");
    let bytes = content.as_bytes();
    let mut tags = Vec::new();
    let mut pos = 0;

    while let Some(rel_idx) = content[pos..].find(&pattern) {
        let start = pos + rel_idx;
        let after = start + pattern.len();
        if !bytes
            .get(after)
            .is_some_and(|b| b.is_ascii_whitespace() || *b == b'/' || *b == b'>')
        {
            pos = after;
            continue;
        }

        let mut i = after;
        let mut brace_depth = 0usize;
        let mut in_quote: Option<u8> = None;
        let mut end = None;

        while i < bytes.len() {
            let b = bytes[i];
            if let Some(q) = in_quote {
                if b == b'\\' {
                    i += 2;
                    continue;
                }
                if b == q {
                    in_quote = None;
                }
            } else {
                match b {
                    b'"' | b'\'' | b'`' => in_quote = Some(b),
                    b'{' => brace_depth += 1,
                    b'}' => brace_depth = brace_depth.saturating_sub(1),
                    b'>' if brace_depth == 0 => {
                        end = Some(i);
                        break;
                    }
                    _ => {}
                }
            }
            i += 1;
        }

        let close_idx = end.unwrap_or_else(|| panic!("unclosed <{tag_name}> JSX tag"));
        tags.push(&content[start..=close_idx]);
        pos = close_idx + 1;
    }

    tags
}

fn non_comment_join(lines: &[&str]) -> String {
    lines
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.starts_with("//") && !l.starts_with("{/*"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn tsx_ui_hot_paths_enforce_tokens_no_fs_and_car_safety() {
    let root = repo_root();
    let mut ts_files = vec![root.join("App.tsx")];
    collect_files_with_exts(&root.join("ui"), &["ts", "tsx"], &mut ts_files);

    for file in ts_files {
        let rel = rel_unix(&file);
        if rel.ends_with(".test.ts") || rel.ends_with(".test.tsx") {
            continue;
        }
        let content = fs::read_to_string(&file).unwrap();

        assert!(
            !content.contains("fs/promises") && !content.contains("node:fs"),
            "UI file {rel} must not import filesystem modules directly"
        );

        if rel != "ui/theme/tokens.ts" {
            for (line_idx, line) in content.lines().enumerate() {
                let bytes = line.as_bytes();
                for i in 0..bytes.len() {
                    if bytes[i] == b'#' && i + 7 <= bytes.len() {
                        let slice = &bytes[i + 1..i + 7];
                        if slice.iter().all(|b| b.is_ascii_hexdigit()) {
                            let next_is_hex =
                                bytes.get(i + 7).is_some_and(|b| b.is_ascii_hexdigit());
                            if !next_is_hex {
                                panic!(
                                    "UI file {rel}:{} contains hardcoded hex color literal; move to ui/theme/tokens.ts",
                                    line_idx + 1
                                );
                            }
                        }
                    }
                }
            }
        }

        if rel == "ui/car/carLayout.tsx" {
            assert_no_forbidden_tokens(&rel, &content, &CAR_FORBIDDEN_TOKENS);
        }
    }
}

#[test]
fn car_reused_components_enforce_driving_safety() {
    let root = repo_root();

    let car_rel = "ui/car/carLayout.tsx";
    let car_layout = fs::read_to_string(root.join(car_rel)).unwrap();
    assert_no_forbidden_tokens(car_rel, &car_layout, &CAR_FORBIDDEN_TOKENS);
    let tracks_panel_tags = extract_jsx_tags(&car_layout, "TracksPanel");
    assert!(
        !tracks_panel_tags.is_empty(),
        "{car_rel} must render at least one <TracksPanel ... />"
    );
    for tag in tracks_panel_tags {
        assert!(
            tag.contains("hideSearch") && !tag.contains("hideSearch={false}"),
            "every <TracksPanel> usage in {car_rel} must pass `hideSearch`: {tag}"
        );
    }

    let tracks_rel = "ui/components/tracks.tsx";
    let tracks = fs::read_to_string(root.join(tracks_rel)).unwrap();
    assert_no_forbidden_tokens(tracks_rel, &tracks, &CAR_FORBIDDEN_TOKENS[1..]);
    let tracks_lines: Vec<&str> = tracks.lines().collect();

    let input_lines: Vec<usize> = tracks_lines
        .iter()
        .enumerate()
        .filter_map(|(idx, line)| contains_jsx_tag(line, "Input").then_some(idx))
        .collect();
    assert!(
        input_lines.len() <= 1,
        "{tracks_rel} must contain at most one <Input> (found {})",
        input_lines.len()
    );
    for idx in input_lines {
        let start = idx.saturating_sub(25);
        let guard_idx = (start..idx)
            .rev()
            .find(|&i| {
                let trimmed = tracks_lines[i].trim();
                !trimmed.starts_with("//")
                    && !trimmed.starts_with("{/*")
                    && trimmed.contains("!props.hideSearch")
            })
            .unwrap_or_else(|| {
                panic!(
                    "<Input> in {tracks_rel}:{} must be guarded by `!props.hideSearch`",
                    idx + 1
                )
            });
        let guard_window = non_comment_join(&tracks_lines[guard_idx.saturating_sub(3)..idx]);
        assert!(
            guard_window.contains("isMobile()") || guard_window.contains("!isCar()"),
            "<Input> in {tracks_rel}:{} must be gated by `isMobile()` or `!isCar()` alongside `!props.hideSearch`",
            idx + 1
        );
        let body_between = non_comment_join(&tracks_lines[guard_idx..idx]);
        assert!(
            !body_between.contains(": null"),
            "<Input> in {tracks_rel}:{} must remain inside the `!props.hideSearch` conditional branch",
            idx + 1
        );
    }

    for (idx, line) in tracks_lines.iter().enumerate() {
        if contains_jsx_tag(line, "EqBarsIndicator") {
            let start = idx.saturating_sub(5);
            let guard_window = non_comment_join(&tracks_lines[start..=idx]);
            assert!(
                guard_window.contains("!isCar()"),
                "<EqBarsIndicator> in {tracks_rel}:{} must be guarded by `!isCar()`",
                idx + 1
            );
        }
    }

    let lyrics_rel = "ui/components/lyricsPanel.tsx";
    let lyrics_panel = fs::read_to_string(root.join(lyrics_rel)).unwrap();
    assert_no_forbidden_tokens(lyrics_rel, &lyrics_panel, &CAR_FORBIDDEN_TOKENS);
}

#[test]
fn file_size_ratchet_prevents_new_bloat_over_500_lines() {
    const DEFAULT_LIMIT: usize = 500;
    let legacy_ceilings: HashMap<&str, usize> = HashMap::from([
        ("crates/yugutou-music-core/src/bilibili.rs", 1312),
        ("crates/yugutou-music-core/src/cache.rs", 650),
        ("crates/yugutou-music-core/src/lyrics.rs", 519),
        ("crates/yugutou-music-core/src/lrclib.rs", 507),
    ]);

    let root = repo_root();
    let mut files = vec![root.join("App.tsx")];
    collect_files_with_exts(&root.join("crates/yugutou-music-core/src"), &["rs"], &mut files);
    collect_files_with_exts(&root.join("ext/yugutou-music-native/src"), &["rs"], &mut files);
    collect_files_with_exts(&root.join("ui"), &["ts", "tsx"], &mut files);

    for file in files {
        let rel = rel_unix(&file);
        let lines = fs::read_to_string(&file).unwrap().lines().count();
        let ceiling = legacy_ceilings
            .get(rel.as_str())
            .copied()
            .unwrap_or(DEFAULT_LIMIT);
        assert!(
            lines <= ceiling,
            "file {rel} has {lines} lines (ceiling {ceiling}); split or extract helpers instead of growing it"
        );
    }
}
