// Bit-per-pixel framebuffer.
use crate::{PANEL_W, PANEL_H};
pub (crate) const ROW_BYTES: usize = PANEL_W / 8;
pub (crate) const COL_BYTES: usize = PANEL_H / 8;

const BYTES: usize = PANEL_H * PANEL_W / 8;

pub struct Framebuffer {
    // Row-major for non-baremetal platforms. Column major for baremetal.
    buffer: [u8; BYTES],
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

    pub const fn is_rowmajor() -> bool {
        // This depends on the build target.
        // In hardware, we store the buffer as a column major bitmap, for performance.
        // Other platforms expect the buffer to be row major.
        cfg!(not(feature = "stm32") )
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0x00);
    }

    pub fn buffer(&self) -> &[u8; BYTES] {
        &self.buffer
    }

    pub fn set(&mut self, x: usize, y: usize) {
        if cfg!(feature = "stm32") {
            let bit = 1 << (y%8);
            let byte = y / 8;
            self.buffer[x*COL_BYTES + byte] |= bit;
        } else {
            let bit = 1 << (7 -(x%8));
            let byte = x / 8;
            self.buffer[y*ROW_BYTES + byte] |= bit;
        }
    }
    pub fn unset(&mut self, x: usize, y: usize) {
        if cfg!(feature = "stm32") {
            let bit = 1 << (y%8);
            let byte = y / 8;
            self.buffer[x*COL_BYTES + byte] &= !bit;
        } else {
            let bit = 1 << (7 - (x%8));
            let byte = x / 8;
            self.buffer[y*ROW_BYTES + byte] &= !bit;
        };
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
