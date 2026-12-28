//! Executable architectural & hot-path guardrails replacing unstructured AGENTS.md rules.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()));
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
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
            let prev = idx.checked_sub(1).and_then(|i| lines.get(i)).copied().unwrap_or("");
            assert!(
                prev.contains("feature = \"updater-transport\""),
                "`pub mod updater_http;` must stay gated under `updater-transport`"
            );
        }
    }

    let mut core_rs = Vec::new();
    collect_rs_files(&root.join("crates/yugutou-music-core/src"), &mut core_rs);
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
fn workspace_keeps_linux_platform_optional_and_forbids_mod_rs() {
    let root = repo_root();
    let root_toml = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(
        root_toml.contains("linux-desktop = [\"dep:nsh-platform-linux\"]"),
        "Cargo.toml must keep `linux-desktop` optional feature for headless CI"
    );
    assert!(
        root_toml.contains("nsh-platform-linux") && root_toml.contains("optional = true"),
        "nsh-platform-linux must stay optional"
    );

    let mut all_rs = Vec::new();
    collect_rs_files(&root.join("src"), &mut all_rs);
    collect_rs_files(&root.join("crates/yugutou-music-core/src"), &mut all_rs);
    for file in all_rs {
        assert_ne!(
            file.file_name().and_then(|s| s.to_str()),
            Some("mod.rs"),
            "use Rust 2018 module layout instead of {}",
            rel_unix(&file)
        );
    }
}

#[test]
fn ui_hot_paths_forbid_sync_fs_hex_colors_and_collection_clones() {
    let root = repo_root();
    let mut ui_files = Vec::new();
    collect_rs_files(&root.join("src/ui"), &mut ui_files);

    let forbidden_clones = [
        ".folders.get().len()",
        ".folders.get().is_empty()",
        ".tracks.get().len()",
        ".tracks.get().is_empty()",
        ".cached_keys.get()",
    ];

    for file in ui_files {
        let rel = rel_unix(&file);
        let content = fs::read_to_string(&file).unwrap();

        assert!(
            !content.contains("std::fs")
                && !content.contains("fs::metadata")
                && !content.contains("fs::read_dir"),
            "UI file {rel} must not perform synchronous filesystem I/O"
        );

        for pat in forbidden_clones {
            assert!(
                !content.contains(pat),
                "UI file {rel} uses collection clone pattern `{pat}`; use `.with(...)` or a derived scalar signal"
            );
        }

        // Scan for hardcoded #RRGGBB hex literals inside strings.
        for (line_idx, line) in content.lines().enumerate() {
            let bytes = line.as_bytes();
            for i in 0..bytes.len() {
                if bytes[i] == b'#' && i + 7 <= bytes.len() {
                    let slice = &bytes[i + 1..i + 7];
                    if slice.iter().all(|b| b.is_ascii_hexdigit()) {
                        let next_is_hex = bytes.get(i + 7).is_some_and(|b| b.is_ascii_hexdigit());
                        if !next_is_hex {
                            panic!(
                                "UI file {rel}:{} contains hardcoded hex color literal; move to src/theme_tokens.rs",
                                line_idx + 1
                            );
                        }
                    }
                }
            }
        }

        if rel == "src/ui/car.rs" {
            assert!(
                !content.contains("input("),
                "car driving HUD ({rel}) must remain free of text inputs"
            );
            assert!(
                !content.contains("Animation::") && !content.contains(".looped("),
                "car driving HUD ({rel}) must forbid loop animations"
            );
        }
    }
}

#[test]
fn file_size_ratchet_prevents_new_bloat_over_500_lines() {
    const DEFAULT_LIMIT: usize = 500;
    let legacy_ceilings: HashMap<&str, usize> = HashMap::from([
        ("crates/yugutou-music-core/src/bilibili.rs", 1312),
        ("src/ui/updater_card.rs", 757),
        ("src/store/updater.rs", 672),
        ("src/theme_tokens.rs", 668),
        ("src/ui/account.rs", 665),
        ("crates/yugutou-music-core/src/cache.rs", 650),
        ("src/store/playback.rs", 645),
        ("src/ui/tracks.rs", 590),
        ("crates/yugutou-music-core/src/lyrics.rs", 519),
        ("crates/yugutou-music-core/src/lrclib.rs", 507),
    ]);

    let root = repo_root();
    let mut files = Vec::new();
    collect_rs_files(&root.join("src"), &mut files);
    collect_rs_files(&root.join("crates/yugutou-music-core/src"), &mut files);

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
