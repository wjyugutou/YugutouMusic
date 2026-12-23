# APM Rust — Project Conventions

- **Architecture**: Cargo workspace with `crates/apm-core` (pure Rust, zero UI dependency) and root `apm-rust` (pure Rust NSH 0.11 UI).
- **Target Platforms**: Windows desktop (`nsh-platform-windows` with `media`), Android mobile & BYD Seal 06 EV 12.8" DiLink 100 car head unit (`nsh package --target android`).
- **Linux WSL Headless Testing**: Keep `nsh-platform-linux` optional behind the `linux-desktop` Cargo feature so `cargo test --workspace` and `nsh test` run cleanly without GTK4 dev libraries.
- **Audio & Anti-Hotlinking**: Always download/cache Bilibili DASH streams through `apm_core::AudioCache` (which sets `Referer: https://www.bilibili.com/` and `User-Agent`) before passing the local `file://` URI to `nsh_core::prelude::audio_player`.
- **Media Controls**: Keep `set_media_metadata`, `set_media_playback_state`, and `set_media_action_handler` synchronized with playback transitions for Windows SMTC and Android/Car `MediaSession`.
