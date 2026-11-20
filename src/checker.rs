use crate::app;
use app::*;
use app::Application;
use crate::BitBuffer;
use crate::font::{Font, UpperLeft};

const W: usize = crate::PANEL_W;
const H: usize = crate::PANEL_H;
const N_KEYS: usize = 16;
const FB_BYTES: usize = W*H/8;

pub struct App {
}
impl Default for App {
    fn default() -> Self {
        App::new()
    }
}
impl App {
    pub const fn new() -> Self {
        Self {}
    }
}

impl Application<{N_KEYS}, {FB_BYTES}> for App {
    fn update(&mut self, keys: &Keys::<{N_KEYS}>, display: &mut Display::<{FB_BYTES}>) {
        const X_STRIDE: usize = 128/8;
        for y in 0 .. 64 {
            for x in (0 ..128).step_by(8) {
                let val = if ((y/8) + (x/8)) %2 == 0 {
                    0
                } else {
                    0xff
                };
                display.buffer[y*X_STRIDE + x/8] = val;
            }
        }
    }
}
