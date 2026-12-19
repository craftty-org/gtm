// Copyright (c) 2026
// Author: prjctimg <prjctimg@outlook.com>
// gtm library crate: TUI + CLI modules. Shared types/audio/mpris live in gtm-core.
//
// This is free software released under the GPL-3.0 license.

pub use gtm_core::{audio, shared};
#[cfg(feature = "mpris")]
pub use gtm_core::mpris;
#[cfg(any(test, feature = "test-support"))]
pub use gtm_core::dst;

pub mod app;
pub mod cli;
pub mod extensions;
pub mod footer;
pub mod glyphs;
pub mod keymap;
pub mod mouse;
pub mod oauth;
pub mod picker;
pub mod progress;
pub mod providers;
pub mod reactive;
pub mod resume;
pub mod theme;
pub mod ui;
pub mod visualizer;
