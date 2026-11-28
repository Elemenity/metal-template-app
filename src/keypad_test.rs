use crate::app::{Framebuffer, Keys, NUM_KEYS};
use crate::app::Application;
// This test app shows the state of the full keypad.
// The onscreen display shows a single dot representing
// each button. The dot increases in size when the button is pressed.
//
// If the keypad is functioning correctly, the app should be able to detect
// simultaneous presses for every button on the device.

// Graphics configuration:
// space allocated for each button in the display
const BLOCK_SIZE: usize = 15;  // 15*4=60 with 1 px avail for spacing.
const BLOCK_SPACING: usize = 1;
// x,y of grid start
const GRID_X: usize = (128-64)/2;
const GRID_Y: usize = 0;

pub struct App {}
impl App {
    pub const fn new() -> Self {
        Self {
        }
    }

    fn set_block(&self, val: bool, x: usize, y: usize, buffer: &mut Framebuffer) {
        for i in 0 .. BLOCK_SIZE*BLOCK_SIZE {
            let dx = i % BLOCK_SIZE;
            let dy = i / BLOCK_SIZE;
            if val {
                buffer.set(x + dx, y + dy);
            } else {
                buffer.unset(x + dx, y + dy);
            }
        }
        // draw marker in upper-left corner of button.
        buffer.set(x, y);
    }

    fn draw(&self, keys: &[bool; NUM_KEYS], display: &mut Framebuffer) {
        for (i, v) in keys.iter().enumerate() {
            // grid x,y is the index
            let gx = i % 4;
            let gy = i / 4;
            // screen x,y is the pixel of the upper left.
            let sx = GRID_X + gx*(BLOCK_SIZE+BLOCK_SPACING);
            let sy = GRID_Y + gy*(BLOCK_SIZE+BLOCK_SPACING);
            self.set_block(*v, sx, sy, display);
        }
    }
}
impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}


impl Application for App {
    fn update(&mut self, keys: &Keys, display: &mut Framebuffer) {
        self.draw(&keys.state, display);
    }
}
