//! 将 `yugutou-music-core` 桥接到 TSX 的 NSH 原生扩展（`nshm`）。

pub mod engine;
pub mod helpers;
pub mod types;

use nsh_core::prelude::*;

use crate::engine::MusicEngine;
use crate::helpers::NativeRuntime;

/// 注册 `NativeRuntime` 与 `MusicEngine`，供 TSX 从 `"yugutou-music-native"` 导入。
#[native_module("yugutou-music-native")]
fn native(registry: &mut Registry) {
    registry.module::<NativeRuntime>().class::<MusicEngine>();
}
