# YugutouMusic

- Architecture: NSH 0.11 `mixed`（TSX UI `App.tsx` + `ui/` 与 Rust 虚拟工作区 `crates/yugutou-music-core` + `ext/yugutou-music-native`）。
- Targets: Windows desktop, Android mobile, BYD Seal 06 EV (12.8" DiLink 100).
- Checks:
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test -p yugutou-music-core --no-default-features`
  - `cargo test --workspace`
  - `nsh check`
  - `nsh compat check --baseline ext/yugutou-music-native ext/yugutou-music-native`
  - `nsh test`
