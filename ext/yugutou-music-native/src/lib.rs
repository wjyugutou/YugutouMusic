//! NSH native extension (`nshm`) bridging `yugutou-music-core` to TSX.

pub mod engine;
pub mod helpers;
pub mod types;

use nsh_core::prelude::*;

use crate::engine::MusicEngine;
use crate::helpers::NativeRuntime;

/// Registers `NativeRuntime` and `MusicEngine` for TSX imports from `"yugutou-music-native"`.
#[native_module("yugutou-music-native")]
fn native(registry: &mut Registry) {
    registry.module::<NativeRuntime>().class::<MusicEngine>();
}
