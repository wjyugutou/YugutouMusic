//! Native desktop entry point (`cargo run` on Windows/macOS, or `cargo run --features linux-desktop` on Linux).

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(all(target_os = "linux", feature = "linux-desktop"))]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

#[cfg(any(
    all(target_os = "linux", feature = "linux-desktop"),
    target_os = "macos",
    target_os = "windows"
))]
fn main() -> impl std::process::Termination {
    env_logger::init();
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<yugutou_music::App>()),
        platform::AppOptions {
            title: "鱼骨头播放器".to_owned(),
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            app_id: "com.apm.music".to_owned(),
            size: (
                yugutou_music::layout::DEFAULT_WINDOW_WIDTH as i32,
                yugutou_music::layout::DEFAULT_WINDOW_HEIGHT as i32,
            ),
            #[cfg(target_os = "windows")]
            appearance: nsh_core::platform::Appearance::Dark,
            ..Default::default()
        },
    )
}

#[cfg(not(any(
    all(target_os = "linux", feature = "linux-desktop"),
    target_os = "macos",
    target_os = "windows"
)))]
fn main() {
    eprintln!(
        "请使用 `nsh run` / `nsh test` / `nsh package --target android|windows` 运行，或在安装 GTK4 后使用 `cargo run --features linux-desktop`。"
    );
}
