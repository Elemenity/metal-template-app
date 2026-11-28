#![cfg_attr(target_arch="arm", no_std)]

pub mod app;
pub mod font;
pub mod keys;

#[cfg(feature = "sdl")]
pub mod sdl;
#[cfg(target_arch = "wasm32")]
pub mod wasm;
#[cfg(feature = "stm32")]
pub mod hw;

// Switch this with your own app.
pub mod framerate_test;
pub type MainApp = framerate_test::App;

pub const N_KEYS: usize = 16;
pub const PANEL_W: usize = 128;
pub const PANEL_H: usize = 64;
pub const FB_BYTES: usize = PANEL_W * PANEL_H / 8;
