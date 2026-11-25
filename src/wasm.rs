use std::sync::Mutex;
use crate::app::Application;
use crate::MainApp;
// Implement the C-ABI for Application, for calling into wasm from the browser.
//
// You shouldn't need to update anything here. As long as your App implements
// Application, this interface should build.
//
const W: usize = crate::PANEL_W;
const H: usize = crate::PANEL_H;
const NUM_KEYS: usize = 16;

const COLOR_ACTIVE: u32 = 0xFFFFFFFF;
const COLOR_INACTIVE: u32 = 0xFF000000;

struct State {
    app: MainApp,
    keys: [bool; NUM_KEYS],
}
struct Scratch {
    // Internal framebuffer is bitmapped, per the Application api.
    internal_framebuffer: crate::app::Framebuffer,
    // Wasm framebuffer is rgba32, for efficient rendering to web canvas.
    wasm_framebuffer: [u32; W*H],
}
impl Scratch {
    pub fn update_fb(&mut self) {
        assert!(crate::app::Framebuffer::is_rowmajor());
        bpp_to_rgba32(&self.internal_framebuffer.buffer(), &mut self.wasm_framebuffer, COLOR_ACTIVE, COLOR_INACTIVE);
    }
}

static FFI_STATE: Mutex<State> = Mutex::new(State {
    app: MainApp::new(),
    keys: [false; NUM_KEYS],
});
static FFI_SCRATCH: Mutex<Scratch> = Mutex::new(Scratch {
    internal_framebuffer: crate::app::Framebuffer::new(),
    wasm_framebuffer: [0; W*H],
});

// TODO: share with sdl.rs impl
// Convert bit-per-pixel to rgba32 image.
fn bpp_to_rgba32(bpp: &[u8; W*H/8], rgba: &mut [u32; W*H], active: u32, inactive: u32) {
    let in_stride = W / 8; // bytes per input row
    let out_stride = W;
    for y in 0 .. H {
        for x in 0 .. W {
            let bit = 1<<(7-x%8);
            let bit = (bpp[y*in_stride + x/8] & bit) != 0;
            rgba[y*out_stride + x] = if bit {
                active
            } else {
                inactive
            };
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    let mut state = FFI_STATE.lock().unwrap();
    state.app = crate::MainApp::default();
}

#[unsafe(no_mangle)]
pub extern "C" fn set_key(idx: usize, value: bool) {
    let mut state = FFI_STATE.lock().unwrap();
    if idx < NUM_KEYS {
        state.keys[idx] = value;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn update() {
    let mut state = FFI_STATE.lock().unwrap();
    let keys = crate::app::Keys {
        state: state.keys.clone(),
    };
    let mut scratch = FFI_SCRATCH.lock().unwrap();
    state.app.update(&keys, &mut scratch.internal_framebuffer);

    scratch.update_fb();
}

#[unsafe(no_mangle)]
pub extern "C" fn framebuffer() -> *const u8 {
    let scratch = FFI_SCRATCH.lock().unwrap();
    return scratch.wasm_framebuffer.as_ptr().cast::<u8>();
}

pub fn hooks() {
    console_error_panic_hook::set_once();
}
