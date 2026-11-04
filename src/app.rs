// Bit per pixel, msb(128) is leftmost.
pub struct Display<const BYTES: usize> {
    pub buffer: [u8; BYTES],
}
impl<const BYTES: usize> Default for Display<BYTES> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const BYTES: usize> Display<BYTES> {
    pub const fn new() -> Self {
        Self {
            buffer: [0_u8; BYTES],
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Keys<const NUM: usize> {
    pub state: [bool; NUM],
}
impl<const NUM: usize> Default for Keys<NUM> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const NUM: usize> Keys<NUM> {
    pub fn new() -> Self {
        Self {
            state: [false; NUM],
        }
    }
}

pub trait Application<const NUM_KEYS: usize, const FB_BYTES: usize> {
    fn update(&mut self, keys: &Keys::<NUM_KEYS>, display: &mut Display::<FB_BYTES>);
}
