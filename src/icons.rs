//! 使用 NSH `canvas` + `Painter::fill_svg` 内联渲染的清晰矢量图标。
//!
//! 使用 Material Symbols 24x24 路径，因此所有三个目标（Windows、Android、
//! 比亚迪海豹 06EV 车机端及 WSL 无头测试）均呈现一致矢量图标，零字体或网络依赖。

use nsh_core::canvas::CanvasGradient;
use nsh_core::prelude::*;

use crate::theme_tokens::{bg_surface_hsla, primary_hover_hsla, primary_hsla};

/// Brand logo SVG path: Concept B (negative-space fishbone play emblem, 512×512).
const BRAND_PLAY_PATH: &str = "M 120 112 C 120 92 142 80 160 90 L 414 234 C 432 244 432 268 414 278 L 160 422 C 142 432 120 420 120 400 Z";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Icon {
    GraphicEq,
    MusicNote,
    LibraryMusic,
    DirectionsCar,
    DesktopWindows,
    PhoneAndroid,
    Person,
    Search,
    PlayArrow,
    Pause,
    SkipPrevious,
    SkipNext,
    FastRewind,
    FastForward,
    Replay10,
    Repeat,
    RepeatOne,
    Shuffle,
    QueueMusic,
    Lyrics,
    Close,
    VolumeUp,
    VolumeOff,
    CloudDone,
    Sparkles,
    ChevronDown,
    Bolt,
    Album,
    MenuOpen,
    OpenInFull,
    MoreHoriz,
    MoreVert,
    Add,
    WindowMinimize,
    WindowMaximize,
    WindowRestore,
    WindowClose,
    ArrowBack,
    QrCodeScanner,
    QrCode2,
    Sync,
    Logout,
    Devices,
    HardDrive,
    DeleteSweep,
    ContentCopy,
    SystemUpdateAlt,
    Refresh,
    OpenInNew,
    Download,
    Verified,
    RestartAlt,
    CheckCircle,
    ErrorOutline,
    FormatListBulleted,
}

impl Icon {
    pub const fn path(self) -> &'static str {
        match self {
            Self::GraphicEq => {
                "M7 18h2V6H7v12zm4 4h2V2h-2v20zm-8-8h2v-4H3v4zm12 4h2V6h-2v12zm4-8v4h2v-4h-2z"
            }
            Self::MusicNote => {
                "M12 3v10.55c-.59-.34-1.27-.55-2-.55-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4V7h4V3h-6z"
            }
            Self::LibraryMusic => {
                "M20 2H8c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zm-2 5h-3v5.5c0 1.38-1.12 2.5-2.5 2.5S10 13.88 10 12.5s1.12-2.5 2.5-2.5c.57 0 1.08.19 1.5.51V5h4v2zM4 6H2v14c0 1.1.9 2 2 2h14v-2H4V6z"
            }
            Self::DirectionsCar => {
                "M18.92 6.01C18.72 5.42 18.16 5 17.5 5h-11c-.66 0-1.21.42-1.42 1.01L3 12v8c0 .55.45 1 1 1h1c.55 0 1-.45 1-1v-1h12v1c0 .55.45 1 1 1h1c.55 0 1-.45 1-1v-8l-2.08-5.99zM6.85 7h10.29l1.08 3.11H5.77L6.85 7zM19 17H5v-5h14v5zM7.5 16c.83 0 1.5-.67 1.5-1.5S8.33 13 7.5 13 6 13.67 6 14.5 6.67 16 7.5 16zm9 0c.83 0 1.5-.67 1.5-1.5s-.67-1.5-1.5-1.5-1.5.67-1.5 1.5.67 1.5 1.5 1.5z"
            }
            Self::DesktopWindows => {
                "M21 2H3c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h7v2H8v2h8v-2h-2v-2h7c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zm0 14H3V4h18v12z"
            }
            Self::PhoneAndroid => {
                "M16 1H8C6.34 1 5 2.34 5 4v16c0 1.66 1.34 3 3 3h8c1.66 0 3-1.34 3-3V4c0-1.66-1.34-3-3-3zm-2 20h-4v-1h4v1zm3.25-3H6.75V4h10.5v14z"
            }
            Self::Person => {
                "M12 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4zm0 2c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4z"
            }
            Self::Search => {
                "M15.5 14h-.79l-.28-.27A6.471 6.471 0 0 0 16 9.5 6.5 6.5 0 1 0 9.5 16c1.61 0 3.09-.59 4.23-1.57l.27.28v.79l5 4.99L20.49 19l-4.99-5zm-6 0C7.01 14 5 11.99 5 9.5S7.01 5 9.5 5 14 7.01 14 9.5 11.99 14 9.5 14z"
            }
            Self::PlayArrow => "M8 5v14l11-7z",
            Self::Pause => "M6 19h4V5H6v14zm8-14v14h4V5h-4z",
            Self::SkipPrevious => "M6 6h2v12H6zm3.5 6l8.5 6V6z",
            Self::SkipNext => "M6 18l8.5-6L6 6v12zM16 6v12h2V6h-2z",
            Self::FastRewind => "M11 18V6l-8.5 6 8.5 6zm.5-6l8.5 6V6l-8.5 6z",
            Self::FastForward => "M4 18l8.5-6L4 6v12zm9-12v12l8.5-6L13 6z",
            Self::Replay10 => {
                "M11.99 5V1l-5 5 5 5V7c3.31 0 6 2.69 6 6s-2.69 6-6 6-6-2.69-6-6h-2c0 4.42 3.58 8 8 8s8-3.58 8-8-3.58-8-8-8zm-1.1 11h-.85v-3.26l-1.01.31v-.69l1.77-.63h.09V16zm4.28-1.76c0 .32-.03.6-.1.82s-.17.42-.29.57-.28.26-.46.33-.38.1-.6.1-.41-.03-.59-.1-.33-.18-.46-.33-.23-.34-.3-.57-.11-.5-.11-.82v-.74c0-.32.03-.6.1-.82s.17-.42.29-.57.28-.26.46-.33.38-.1.59-.1.41.03.59.1.34.18.46.33.23.34.3.57.11.5.11.82v.74zm-.85-.86c0-.19-.01-.35-.04-.48s-.07-.23-.12-.31-.12-.14-.2-.17-.16-.05-.25-.05-.18.02-.25.05-.14.09-.19.17-.09.18-.12.31-.04.29-.04.48v.97c0 .19.01.35.04.48s.07.23.12.31.12.14.2.17.16.05.25.05.18-.02.25-.05.14-.09.19-.17.09-.19.12-.32.04-.29.04-.49v-.95z"
            }
            Self::Repeat => "M7 7h10v3l4-4-4-4v3H5v6h2V7zm10 10H7v-3l-4 4 4 4v-3h12v-6h-2v4z",
            Self::RepeatOne => {
                "M7 7h10v3l4-4-4-4v3H5v6h2V7zm10 10H7v-3l-4 4 4 4v-3h12v-6h-2v4zm-4-2V9h-1l-2 1v1h1.5v4H13z"
            }
            Self::Shuffle => {
                "M10.59 9.17L5.41 4 4 5.41l5.17 5.17 1.42-1.41zM14.5 4l2.04 2.04L4 18.59 5.41 20 17.96 7.46 20 9.5V4h-5.5zm.33 9.41l-1.41 1.41 3.13 3.13L14.5 20H20v-5.5l-2.04 2.04-3.13-3.13z"
            }
            Self::QueueMusic => {
                "M15 6H3v2h12V6zm0 4H3v2h12v-2zM3 16h8v-2H3v2zM17 6v8.18c-.31-.11-.65-.18-1-.18-1.66 0-3 1.34-3 3s1.34 3 3 3 3-1.34 3-3V8h3V6h-5z"
            }
            Self::Lyrics => {
                "M14 9c0-2.04 1.24-3.79 3-4.57V4c0-1.1-.9-2-2-2H4c-1.1 0-2 .9-2 2v18l4-4h9c1.1 0 2-.9 2-2v-2.42c-1.76-.78-3-2.53-3-4.58zM10 14H6v-2h4v2zm3-3H6V9h7v2zm0-3H6V6h7v2zm7-5.82V9.5c-.31-.11-.65-.18-1-.18-1.66 0-3 1.34-3 3s1.34 3 3 3 3-1.34 3-3V5h2V2.18h-4z"
            }
            Self::Close => {
                "M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"
            }
            Self::VolumeUp => {
                "M3 9v6h4l5 5V4L7 9H3zm13.5 3c0-1.77-1.02-3.29-2.5-4.03v8.05c1.48-.73 2.5-2.25 2.5-4.02zM14 3.23v2.06c2.89.86 5 3.54 5 6.71s-2.11 5.85-5 6.71v2.06c4.01-.91 7-4.49 7-8.77s-2.99-7.86-7-8.77z"
            }
            Self::VolumeOff => {
                "M16.5 12c0-1.77-1.02-3.29-2.5-4.03v2.21l2.45 2.45c.03-.2.05-.41.05-.63zm2.5 0c0 .94-.2 1.82-.54 2.64l1.51 1.51C20.63 14.91 21 13.5 21 12c0-4.28-2.99-7.86-7-8.77v2.06c2.89.86 5 3.54 5 6.71zM4.27 3L3 4.27 7.73 9H3v6h4l5 5v-6.73l4.25 4.25c-.67.52-1.42.93-2.25 1.18v2.06c1.38-.31 2.63-.95 3.69-1.81L19.73 21 21 19.73l-9-9L4.27 3zM12 4L9.91 6.09 12 8.18V4z"
            }
            Self::CloudDone => {
                "M19.35 10.04C18.67 6.59 15.64 4 12 4 9.11 4 6.6 5.64 5.35 8.04 2.34 8.36 0 10.91 0 14c0 3.31 2.69 6 6 6h13c2.76 0 5-2.24 5-5 0-2.64-2.05-4.78-4.65-4.96zM10 17l-3.5-3.5 1.41-1.41L10 14.17 15.18 9l1.41 1.41L10 17z"
            }
            Self::Sparkles => {
                "M19 9l1.25-2.75L23 5l-2.75-1.25L19 1l-1.25 2.75L15 5l2.75 1.25L19 9zm-7.5.5L9 4 6.5 9.5 1 12l5.5 2.5L9 20l2.5-5.5L17 12l-5.5-2.5zM19 15l-1.25 2.75L15 19l2.75 1.25L19 23l1.25-2.75L23 19l-2.75-1.25L19 15z"
            }
            Self::ChevronDown => "M7.41 8.59L12 13.17l4.59-4.58L18 10l-6 6-6-6 1.41-1.41z",
            Self::Bolt => {
                "M11 21h-1l1-7H7.5c-.58 0-.57-.32-.38-.66.19-.34.05-.08.07-.12C8.48 10.94 10.42 7.54 13 3h1l-1 7h3.5c.49 0 .56.33.47.51l-.07.15C12.96 17.55 11 21 11 21z"
            }
            Self::Album => {
                "M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm0 14.5c-2.49 0-4.5-2.01-4.5-4.5S9.51 7.5 12 7.5s4.5 2.01 4.5 4.5-2.01 4.5-4.5 4.5zm0-5.5c-.55 0-1 .45-1 1s.45 1 1 1 1-.45 1-1-.45-1-1-1z"
            }
            Self::MenuOpen => {
                "M3 18h13v-2H3v2zm0-5h10v-2H3v2zm0-7v2h13V6H3zm18 9.59L17.42 12 21 8.41 19.59 7l-5 5 5 5L21 15.59z"
            }
            Self::OpenInFull => "M21 11V3h-8l3.29 3.29-10 10L3 13v8h8l-3.29-3.29 10-10z",
            Self::MoreHoriz => {
                "M6 10c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2zm12 0c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2zm-6 0c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2z"
            }
            Self::MoreVert => {
                "M12 8c1.1 0 2-.9 2-2s-.9-2-2-2-2 .9-2 2 .9 2 2 2zm0 2c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2zm0 6c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2z"
            }
            Self::Add => "M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6v2z",
            Self::WindowMinimize => "M5 11.25h14v1.5H5z",
            Self::WindowMaximize => "M5 5h14v14H5V5zm1.5 1.5v11h11v-11h-11z",
            Self::WindowRestore => {
                "M7.5 4.5h12v12h-2v-1.5h.5v-9h-9v.5H7.5v-2zM4.5 7.5h12v12h-12v-12zm1.5 1.5v9h9v-9H6z"
            }
            Self::WindowClose => {
                "M6.4 5.34L12 10.94l5.6-5.6 1.06 1.06L13.06 12l5.6 5.6-1.06 1.06L12 13.06l-5.6 5.6-1.06-1.06L10.94 12l-5.6-5.6 1.06-1.06z"
            }
            Self::ArrowBack => {
                "M20 11H7.83l5.59-5.59L12 4l-8 8 8 8 1.41-1.41L7.83 13H20v-2z"
            }
            Self::QrCodeScanner => {
                "M9.5 6.5v3h-3v-3h3M11 5H5v6h6V5zm-1.5 9.5v3h-3v-3h3M11 13H5v6h6v-6zm6.5-6.5v3h-3v-3h3M19 5h-6v6h6V5zm-6 8h1.5v1.5H13V13zm1.5 1.5H16V16h-1.5v-1.5zM16 13h1.5v1.5H16V13zm-3 3h1.5v1.5H13V16zm1.5 1.5H16V19h-1.5v-1.5zM16 16h1.5v1.5H16V16zm1.5-1.5H19V16h-1.5v-1.5zm0 3H19V19h-1.5v-1.5zM22 7h-2V4h-3V2h5v5zm0 15v-5h-2v3h-3v2h5zM2 22h5v-2H4v-3H2v5zM2 2v5h2V4h3V2H2z"
            }
            Self::QrCode2 => {
                "M15 21h-2v-2h2v2zm-2-7h-2v5h2v-5zm8-2h-2v4h2v-4zm-2-2h-2v2h2v-2zM7 12H5v2h2v-2zm-2-2H3v2h2v-2zm7-5h2V3h-2v2zm-7.5-.5v3h3v-3h-3zM9 9H3V3h6v6zm-4.5 7.5v3h3v-3h-3zM9 21H3v-6h6v6zm7.5-16.5v3h3v-3h-3zM21 9h-6V3h6v6zm-2 10v-3h-4v2h2v3h4v-2h-2zm-2-7h-4v2h4v-2zm-4-2H7v2h2v2h2v-2h2v-2zm1-1V7h-2V5h-2v4h4zM6.75 5.25h-1.5v1.5h1.5v-1.5zm0 12h-1.5v1.5h1.5v-1.5zm12-12h-1.5v1.5h1.5v-1.5z"
            }
            Self::Sync => {
                "M12 4V1L8 5l4 4V6c3.31 0 6 2.69 6 6 0 1.01-.25 1.97-.7 2.8l1.46 1.46C19.54 15.03 20 13.57 20 12c0-4.42-3.58-8-8-8zm0 14c-3.31 0-6-2.69-6-6 0-1.01.25-1.97.7-2.8L5.24 7.74C4.46 8.97 4 10.43 4 12c0 4.42 3.58 8 8 8v3l4-4-4-4v3z"
            }
            Self::Logout => {
                "M17 7l-1.41 1.41L18.17 11H8v2h10.17l-2.58 2.58L17 17l5-5zM4 5h8V3H4c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h8v-2H4V5z"
            }
            Self::Devices => {
                "M4 6h18V4H4c-1.1 0-2 .9-2 2v11H0v3h14v-3H4V6zm19 2h-6c-.55 0-1 .45-1 1v10c0 .55.45 1 1 1h6c.55 0 1-.45 1-1V9c0-.55-.45-1-1-1zm-1 9h-4v-7h4v7z"
            }
            Self::HardDrive => {
                "M2 20h20v-4H2v4zm2-3h2v2H4v-2zM2 4v4h20V4H2zm4 3H4V5h2v2zm-4 7h20v-4H2v4zm2-3h2v2H4v-2z"
            }
            Self::DeleteSweep => {
                "M15 16h4v2h-4zm0-8h7v2h-7zm0 4h6v2h-6zM3 18c0 1.1.9 2 2 2h6c1.1 0 2-.9 2-2V8H3v10zM14 5h-3l-1-1H6L5 5H2v2h12z"
            }
            Self::ContentCopy => {
                "M16 1H4c-1.1 0-2 .9-2 2v14h2V3h12V1zm3 4H8c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h11c1.1 0 2-.9 2-2V7c0-1.1-.9-2-2-2zm0 16H8V7h11v14z"
            }
            Self::SystemUpdateAlt => {
                "M12 16.5l4-4h-3v-9h-2v9H8l4 4zm9-13h-6v1.99h6v14.03H3V5.49h6V3.5H3c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h18c1.1 0 2-.9 2-2v-14c0-1.1-.9-2-2-2z"
            }
            Self::Refresh => {
                "M17.65 6.35A7.958 7.958 0 0 0 12 4c-4.42 0-7.99 3.58-7.99 8s3.57 8 7.99 8c3.73 0 6.84-2.55 7.73-6h-2.08A5.99 5.99 0 0 1 12 18c-3.31 0-6-2.69-6-6s2.69-6 6-6c1.66 0 3.14.69 4.22 1.78L13 11h7V4l-2.35 2.35z"
            }
            Self::OpenInNew => {
                "M19 19H5V5h7V3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14c1.1 0 2-.9 2-2v-7h-2v7zM14 3v2h3.59l-9.83 9.83 1.41 1.41L19 6.41V10h2V3h-7z"
            }
            Self::Download => "M5 20h14v-2H5v2zM19 9h-4V3H9v6H5l7 7 7-7z",
            Self::Verified => {
                "M23 12l-2.44-2.79.34-3.69-3.61-.82-1.89-3.2L12 2.96 8.6 1.5 6.71 4.69 3.1 5.5l.34 3.7L1 12l2.44 2.79-.34 3.7 3.61.82L8.6 22.5l3.4-1.47 3.4 1.46 1.89-3.19 3.61-.82-.34-3.69L23 12zm-12.91 4.72l-3.8-3.81 1.48-1.48 2.32 2.33 5.85-5.87 1.48 1.48-7.33 7.35z"
            }
            Self::RestartAlt => {
                "M12 5V2L8 6l4 4V7c3.31 0 6 2.69 6 6 0 2.97-2.17 5.43-5 5.91v2.02c3.95-.49 7-3.85 7-7.93 0-4.42-3.58-8-8-8zm-6 8c0-1.65.67-3.15 1.76-4.24L6.34 7.34A8.014 8.014 0 0 0 4 13c0 4.08 3.05 7.44 7 7.93v-2.02c-2.83-.48-5-2.94-5-5.91z"
            }
            Self::CheckCircle => {
                "M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm-2 15l-5-5 1.41-1.41L10 14.17l7.59-7.59L19 8l-9 9z"
            }
            Self::ErrorOutline => {
                "M11 15h2v2h-2zm0-8h2v6h-2zm.99-5C6.47 2 2 6.48 2 12s4.47 10 9.99 10C17.52 22 22 17.52 22 12S17.52 2 11.99 2zM12 20c-4.42 0-8-3.58-8-8s3.58-8 8-8 8 3.58 8 8-3.58 8-8 8z"
            }
            Self::FormatListBulleted => {
                "M4 10.5c-.83 0-1.5.67-1.5 1.5s.67 1.5 1.5 1.5 1.5-.67 1.5-1.5-.67-1.5-1.5-1.5zm0-6c-.83 0-1.5.67-1.5 1.5S3.17 7.5 4 7.5 5.5 6.83 5.5 6 4.83 4.5 4 4.5zm0 12c-.83 0-1.5.68-1.5 1.5s.68 1.5 1.5 1.5 1.5-.68 1.5-1.5-.67-1.5-1.5-1.5zM7 19h14v-2H7v2zm0-6h14v-2H7v2zm0-8v2h14V5H7z"
            }
        }
    }
}

/// Renders a static vector icon of `size_pt` tinted with `color`.
pub fn icon(kind: Icon, size_pt: f32, color: Hsla) -> impl IntoElement {
    let scale = size_pt / 24.0;
    canvas(move || {
        Painter::new()
            .save()
            .scale(scale, scale)
            .fill_color(color)
            .fill_svg(kind.path())
            .restore()
    })
    .w(px(size_pt))
    .h(px(size_pt))
    .flex_shrink_0()
    .pointer_events(PointerEvents::None)
}

/// Renders a reactive vector icon whose glyph or tint updates with signals.
pub fn icon_reactive(
    icon_fn: impl Fn() -> Icon + 'static,
    size_pt: f32,
    color_fn: impl Fn() -> Hsla + 'static,
) -> impl IntoElement {
    let scale = size_pt / 24.0;
    canvas(move || {
        Painter::new()
            .save()
            .scale(scale, scale)
            .fill_color(color_fn())
            .fill_svg(icon_fn().path())
            .restore()
    })
    .w(px(size_pt))
    .h(px(size_pt))
    .flex_shrink_0()
    .pointer_events(PointerEvents::None)
}

/// Renders the "鱼骨头播放器" brand logo in Tactical Cyber-HUD Electric Cyan (`#00F0FF`)
/// over deep carbon black (`#0A0C10`).
pub fn brand_logo(size_fn: impl Fn() -> f32 + Clone + 'static) -> impl IntoElement {
    let s_draw = size_fn.clone();
    let s_w = size_fn.clone();
    let s_h = size_fn;

    let bg = bg_surface_hsla();
    let grad_start = primary_hover_hsla();
    let grad_end = primary_hsla();

    canvas(move || {
        let scale = s_draw() / 512.0;
        let play_grad = CanvasGradient::linear(point(px(0.0), px(0.0)), point(px(512.0), px(512.0)))
            .add_color_stop(Percentage(0.0), grad_start)
            .add_color_stop(Percentage(1.0), grad_end);

        Painter::new()
            .save()
            .scale(scale, scale)
            // Deep carbon black industrial rounded square background
            .begin_path()
            .round_rect(bounds(point(px(0.0), px(0.0)), Size::new(px(512.0), px(512.0))), px(76.0))
            .fill_color(bg)
            .fill()
            // Solid Electric Cyan rounded play emblem
            .fill_style(play_grad)
            .fill_svg(BRAND_PLAY_PATH)
            // Negative-space fishbone soundwave ribs & spine
            .fill_color(bg)
            .begin_path()
            .round_rect(bounds(point(px(156.0), px(246.0)), Size::new(px(164.0), px(20.0))), px(10.0))
            .round_rect(bounds(point(px(176.0), px(210.0)), Size::new(px(18.0), px(92.0))), px(9.0))
            .round_rect(bounds(point(px(210.0), px(180.0)), Size::new(px(18.0), px(152.0))), px(9.0))
            .round_rect(bounds(point(px(244.0), px(200.0)), Size::new(px(18.0), px(112.0))), px(9.0))
            .round_rect(bounds(point(px(278.0), px(222.0)), Size::new(px(18.0), px(68.0))), px(9.0))
            .fill()
            // Eye cutout
            .begin_path()
            .arc(348.0, 256.0, 14.0, 0.0, std::f32::consts::TAU)
            .fill()
            .restore()
    })
    .w(move || px(s_w()))
    .h(move || px(s_h()))
    .flex_shrink_0()
    .pointer_events(PointerEvents::None)
}
