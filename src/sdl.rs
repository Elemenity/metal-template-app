// SDL driver for Application.
use sdl2::event::Event;
use sdl2::pixels::Color;
use sdl2::keyboard::Keycode;
use std::time::Duration;

use crate::app::*;

#[derive(Clone)]
pub struct Keymap<const NUM: usize> {
    pub keys: [Keycode; NUM],
}

pub struct SDLApp<const NUM_KEYS: usize, const FB_BYTES: usize> {
    run: bool,
    keymap: Keymap::<NUM_KEYS>,
    event_pump: sdl2::EventPump,
    canvas: sdl2::render::WindowCanvas,
    dims: (u32, u32),
}

impl<const NUM_KEYS: usize, const FB_BYTES: usize> SDLApp<NUM_KEYS, FB_BYTES> {
    pub fn new(title: &str, dims: (usize, usize), scale: usize, keymap: Keymap::<NUM_KEYS>) -> Result<Self, String> {
        let dims = (dims.0 as u32, dims.1 as u32);
        let sdl_context = sdl2::init()
            .map_err(|e| format!("Failed to init sdl: {e}"))?;
        let video_subsystem = sdl_context.video().unwrap();

        let window = video_subsystem.window(title, dims.0*scale as u32, dims.1*scale as u32)
            .position_centered()
            .build()
            .unwrap();

        let mut canvas = window.into_canvas().build().unwrap();

        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();
        canvas.present();
        let event_pump = sdl_context.event_pump().unwrap();
        Ok(Self {
            run: true,
            keymap,
            event_pump,
            canvas,
            dims,
        })
    }

    fn update_keys(&mut self, keys: &mut Keys::<NUM_KEYS>) {
        for ev in self.event_pump.poll_iter() {
            let (idx, pressed) = match ev {
                Event::Quit {..} => {
                    self.run = false;
                    continue;
                }
                Event::KeyDown { keycode, .. } => {
                    let Some(keycode) = keycode else {
                        continue;
                    };
                    if let Some(idx) = self.keymap.keys.into_iter().position(|k| *k == *keycode) {
                        (idx, true)
                    } else {
                        continue;
                    }
                }
                Event::KeyUp { keycode, .. } => {
                    let Some(keycode) = keycode else {
                        continue;
                    };
                    if let Some(idx) = self.keymap.keys.into_iter().position(|k| *k == *keycode) {
                        (idx, false)
                    } else {
                        continue;
                    }
                }
                _ => { continue; }
            };
            keys.state[idx] = pressed;
        }
    }

    fn bpp_to_rgba32(&self, display: &[u8], texture: &mut [u32]) {
        let (w, h) = (self.dims.0 as usize, self.dims.1 as usize);
        let in_stride = w / 8; // bytes per input row
        let out_stride = w;
        for y in 0 .. h {
            for x in 0 .. w {
                let bit = 1<<(7-x%8);
                let bit = (display[y*in_stride + x/8] & bit) != 0;
                texture[y*out_stride + x] = if bit {
                    0xFFFFFFFF
                } else {
                    0xFF000000
                };
            }
        }
    }

    fn u32_as_u8(data: &[u32]) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                data.as_ptr() as *const u8,
                std::mem::size_of_val(data))
        }
    }

    pub fn run<APP: Application<NUM_KEYS, FB_BYTES>>(&mut self, app: &mut APP) {
        let mut keys = Keys::<NUM_KEYS>::new();
        let mut display = Display::<FB_BYTES>::default();
        let creator = self.canvas.texture_creator();
        let mut texture = creator
            .create_texture_streaming(
                sdl2::pixels::PixelFormatEnum::RGBA32,
                self.dims.0,
                self.dims.1,).unwrap();

        // Apps render to a bitmap, reducing memory requirements for the embedded use-case.
        // We convert to rgba32 for SDL which runs on less constrained hardware.
        let mut rgba32: Vec<u32> = vec![0; self.dims.0 as usize * self.dims.1 as usize];

        while self.run {
            self.update_keys(&mut keys);
            app.update(&keys, &mut display);

            self.bpp_to_rgba32(&display.buffer, &mut rgba32);
            texture.update(/*rect*/None, Self::u32_as_u8(&rgba32), self.dims.0 as usize * 4)
                .unwrap();
            self.canvas.copy(&texture, /*src*/None, /*dst*/None)
                .unwrap();

            self.canvas.present();
            ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
        }
    }
}

