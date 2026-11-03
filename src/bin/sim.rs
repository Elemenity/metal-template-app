use metal_template_app as crt;
extern crate sdl2;
use sdl2::keyboard::Keycode;

use crt::{PANEL_W, PANEL_H};

// App impl
use crt::app;

// Draw each hardware pixel as SCALE*SCALE pixels.
const SCALE: usize = 4;

pub fn main() {
    let mut sdl = crt::sdl::SDLApp::new(
        "demo_tennis_app",
        (PANEL_W, PANEL_H), SCALE,
        crt::sdl::Keymap {
            keys: [
                // Emulate the 4x4 keypad on the left of a
                // qwerty keyboard layout.
                //
                // 0 1 2 3
                // 4 5 6 7
                // 8 9 10 11
                // 12 13 14 15
                // On a qwerty keyboard, this
                // starts on the number row on the left
                // of the keyboard
                Keycode::NUM_1,
                Keycode::NUM_2,
                Keycode::NUM_3,
                Keycode::NUM_4,
                Keycode::Q,
                Keycode::W,
                Keycode::E,
                Keycode::R,
                Keycode::A,
                Keycode::S,
                Keycode::D,
                Keycode::F,
                Keycode::Z,
                Keycode::X,
                Keycode::C,
                Keycode::V,
            ],
        }
    ).unwrap();
    let mut app = crt::tennis::App::new();

    sdl.run(&mut app);
}
