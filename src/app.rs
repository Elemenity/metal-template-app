// Bit-per-pixel framebuffer.
// Row-major.
use crate::{PANEL_W, PANEL_H};
pub (crate) const ROW_BYTES: usize = PANEL_W / 8;
const BYTES: usize = PANEL_H * ROW_BYTES;
pub struct Framebuffer {
    pub buffer: [u8; BYTES],
}
impl Default for Framebuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl Framebuffer {
    pub const fn new() -> Self {
        Self {
            buffer: [0_u8; BYTES],
        }
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0x00);
    }

    pub fn buffer_colmajor(&self) -> &[u8; BYTES] {
        // TODO: add panic to row-major impl
        &self.buffer
    }

    pub fn set_col(&mut self, x: usize, y: usize, val: u8) {
        // set a column, starting at upper left={x,y}.
        // Y must be a multiple of 8. 
        // Use set() instead of individual pixels.
        assert!(y.is_multiple_of(8));
        self.buffer[y*ROW_BYTES + x/8] = val;
    }

    pub fn set(&mut self, x: usize, y: usize) {
        let bit = 1 << (7 -(x%8));
        let byte = x / 8;
        self.buffer[y*ROW_BYTES + byte] |= bit;
    }
    pub fn unset(&mut self, x: usize, y: usize) {
        let bit = 1 << (7 - (x%8));
        let byte = x / 8;
        self.buffer[y*ROW_BYTES + byte] &= !bit;
    }
}

pub const NUM_KEYS: usize = 16;
#[derive(Clone, PartialEq)]
pub struct Keys {
    pub state: [bool; NUM_KEYS],
}
impl Default for Keys {
    fn default() -> Self {
        Self::new()
    }
}

impl Keys {
    pub fn new() -> Self {
        Self {
            state: [false; NUM_KEYS],
        }
    }
}

pub trait Application {
    fn update(&mut self, keys: &Keys, display: &mut Framebuffer);
}
