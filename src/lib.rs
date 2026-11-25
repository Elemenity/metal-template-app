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
pub mod tennis;
pub type MainApp = tennis::App;

pub const N_KEYS: usize = 16;
pub const PANEL_W: usize = 128;
pub const PANEL_H: usize = 64;
pub const FB_BYTES: usize = PANEL_W * PANEL_H / 8;

pub struct BitBuffer<'a> {
    pub width: usize,
    pub height: usize,
    pub data:  &'a mut [u8],
}
impl<'a> BitBuffer<'a> {
    pub fn set(&mut self, x: usize, y: usize) {
        let bit = 7 - (x % 8);
        let byte = x / 8;
        let stride = self.width / 8;
        self.data[y*stride + byte] |= 1<<bit;
    }
    pub fn unset(&mut self, x: usize, y: usize) {
        let bit = 7 - (x % 8);
        let byte = x / 8;
        let stride = self.width / 8;
        self.data[y*stride + byte] &= !(1<<bit);
    }
    pub fn clear(&mut self) {
        let bytes = self.width / 8;
        for y in 0 .. self.height {
            for x in 0 .. bytes {
                self.data[y*bytes + x] = 0;
            }
        }
    }
}

