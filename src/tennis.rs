use crate::app;
use app::*;
use app::Application;
use crate::BitBuffer;
use crate::font::{Font, UpperLeft};

const W: usize = crate::PANEL_W;
const H: usize = crate::PANEL_H;
const N_KEYS: usize = 16;
const FB_BYTES: usize = W*H/8;

// simple ping-pong / tennis game
const PADDLE_HEIGHT: f32 = 10.0;
const BALL_SPEED: f32 = 30.0 / 60.0;
const PADDLE_SPEED: f32 = BALL_SPEED;

// Key mapping
// Qwerty keymapping:
// 1 2 3 4
// Q W E R
// A S D F
// Z X C V
//
// 1 and Z move p1 up and down
// 4 and V move p2 up and down
const KEY_P1_UP: usize = 0; // Key 1 on Qwerty,
const KEY_P1_DOWN: usize = 12; // Key Z on Qwerty,
const KEY_P2_UP: usize = 3; // Key 4 on Qwerty,
const KEY_P2_DOWN: usize = 15; // Key D on Qwerty,

pub struct App {
    score_p1: u32,
    score_p2: u32,

    // y coord of top of paddle.
    y_p1: f32,
    y_p2: f32,

    ball: (f32, f32),
    ball_vel_y: f32,
    ball_vel_x: f32,
}
impl Default for App {
    fn default() -> Self {
        App::new()
    }
}
impl App {
    pub const fn new() -> Self {
        let midy = H as f32 / 2.0;
        let mut app = App {
            score_p1: 0,
            score_p2: 0,
            y_p1: midy,
            y_p2: midy,

            ball: (0.0, 0.0),
            ball_vel_y: 1.0,
            ball_vel_x: 1.0,
        };
        app.reset_ball();
        app
    }

    const fn reset_ball(&mut self) {
        self.ball = (W as f32/2.0, H as f32/2.0);
    }

    fn draw_paddle<'a>(&self, pos: (u32, u32), buffer: &mut BitBuffer<'a>) {
        let (x, ystart) = pos;
        let bit = 7 - (x % 8);
        let byte = (x / 8) as usize;

        let stride = buffer.width / 8;
        for y in 0 .. PADDLE_HEIGHT as usize {
            let y = ystart as usize + y;
            buffer.data[y*stride + byte] |= 1<<bit;
        }
    }
    fn draw<'a>(&self, buffer: &mut BitBuffer<'a>) {
        self.cls(buffer);
        let font = crate::font::FontSmall{};
        // Note: Only single-digit scores render
        font.draw(self.score_p1 as usize % 10,
            &UpperLeft{left: 8, top: 0}, buffer);
        font.draw(self.score_p2 as usize % 10,
            &UpperLeft{left: W-16, top: 0}, buffer);

        self.draw_paddle((0, self.y_p1 as u32), buffer);
        self.draw_paddle((W as u32-1, self.y_p2 as u32), buffer);

        buffer.set(self.ball.0 as usize, self.ball.1 as usize);
    }

    fn cls<'a>(&self, buffer: &mut BitBuffer<'a>) {
        // clear screen
        let bytes = buffer.width / 8;
        for y in 0 .. buffer.height {
            for x in 0 .. bytes {
                buffer.data[y*bytes + x] = 0;
            }
        }
    }

    fn update_paddle(start: f32, dy: f32) -> f32 {
        let mut y = start + dy;
        if y < 0.0 {
            y = 0.0;
        }
        if y + PADDLE_HEIGHT >= H as f32 {
            y = H as f32 - PADDLE_HEIGHT;
        }
        y
    }
    fn input(&mut self, keys: &Keys::<{N_KEYS}>) {
        let mut dy = 0.0;
        if keys.state[KEY_P1_UP] {
            dy = 0.0 - PADDLE_SPEED;
        }
        if keys.state[KEY_P1_DOWN] {
            dy = PADDLE_SPEED;
        }
        self.y_p1 = Self::update_paddle(self.y_p1, dy);

        let mut dy = 0.0;
        if keys.state[KEY_P2_UP] {
            dy = 0.0 - PADDLE_SPEED;
        }
        if keys.state[KEY_P2_DOWN] {
            dy = PADDLE_SPEED;
        }
        self.y_p2 = Self::update_paddle(self.y_p2, dy);

    }

    fn within_paddle(paddle_start: f32, y: f32) -> bool {
        y >= paddle_start && y < paddle_start + PADDLE_HEIGHT
    }

    pub fn tick(&mut self) {
        // move ball
        self.ball.0 += self.ball_vel_x;
        self.ball.1 += self.ball_vel_y;

        // check for edge bounce
        if self.ball.1 < 0.0 {
            self.ball.1 = 0.0;
            self.ball_vel_y *= -1.0;
        }
        if self.ball.1 >= H as f32 {
            self.ball.1 = H as f32 - 1.0;
            self.ball_vel_y *= -1.0;
        }

        // check for paddle bounce.
        if self.ball.0 == 0.0 &&
           Self::within_paddle(self.y_p1, self.ball.1) {
                self.ball_vel_x *= -1.0;
        }
        if self.ball.0 == W as f32-1.0 &&
            Self::within_paddle(self.y_p2, self.ball.1) {
                self.ball_vel_x *= -1.0;
            }


        // check for scoring
        if self.ball.0 < 0.0 {
            self.score_p2 += 1;
            self.reset_ball();
        }
        if self.ball.0 >= W as f32 {
            self.score_p1 += 1;
            self.reset_ball();
        }
    }
}

impl Application<{N_KEYS}, {FB_BYTES}> for App {
    fn update(&mut self, keys: &Keys::<{N_KEYS}>, display: &mut Display::<{FB_BYTES}>) {
        self.input(keys);
        self.tick();
        let mut buf = BitBuffer {
            width: W,
            height: H,
            data: &mut display.buffer,
        };
        self.draw(&mut buf);
    }
}
