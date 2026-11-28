// This app updates a counter on screen as quickly as possible,
// and shows the counter in the form
// aa:bb:cc
//
// CC is the number of frames, and rolls over into +1 on bb after 60.
//
// When running at 60 fps, BB is equivalent to seconds and AA is equivalent
// to minutes.
//
// This can be used to quickly test the speed of the main-loop on the device
// and the application framework.
use crate::app::*;
use crate::font::{Font, UpperLeft};


// simple stopwatch, assumes update() gets called ~ 60 hz
pub struct App {
    frames: usize,
    seconds: usize,
    minutes: usize,
}
impl App {
    pub const fn new() -> App {
        App {
            frames: 0,
            seconds: 0,
            minutes: 0,
        }
    }

    fn tick(&mut self) {
        self.frames += 1;
        if self.frames >= 60 {
            self.frames -= 60;
            self.seconds += 1;
        }

        if self.seconds >= 60 {
            self.seconds -= 60;
            self.minutes += 1;
        }

        if self.minutes >= 60 {
            self.minutes -= 60;
        }
    }

    fn draw(&self, buf: &mut Framebuffer) {
        let font = crate::font::FontSmall{};
        let colon = font.charset().iter().position(|byte| *byte == b':').unwrap();
        fn draw_decimal(val: usize, pos: UpperLeft, buf: &mut Framebuffer) {
            let font = crate::font::FontSmall{};
            let tens = (val / 10) % 10;
            font.draw(tens, &pos, buf);
            let ones = val % 10;
            font.draw(ones, &UpperLeft{left: pos.left+8, top: pos.top}, buf);
        }

        let mut x = 0;
        draw_decimal(self.minutes, UpperLeft{left:0, top: 0}, buf); x += 16;

        font.draw(colon, &UpperLeft{left:x, top: 0}, buf); x += 8;
        draw_decimal(self.seconds, UpperLeft{left:x, top: 0}, buf); x += 16;

        font.draw(colon, &UpperLeft{left:x, top: 0}, buf); x += 8;
        draw_decimal(self.frames, UpperLeft{left:x, top: 0}, buf);
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl Application for App {
    fn update(&mut self, _keys: &Keys, disp: &mut Framebuffer) {
        self.tick();
        self.draw(disp);
    }
}
