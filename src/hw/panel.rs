// use embedded_hal::i2c::{I2c, Operation};
// use stm32f4xx_hal::prelude::_embedded_hal_blocking_i2c_Write as Write;
use embedded_hal::i2c::I2c as Write;
use crate::app::Framebuffer;

// The 128x64 panel uses I2C.

const W: usize = crate::PANEL_W;
const H: usize = crate::PANEL_H;

pub struct Panel<'a, I> {
    i2c: &'a mut I,
}

impl<'a, I, E> Panel<'a, I>
where
    I: Write<Error = E>,  E: core::fmt::Debug,
{
    pub fn new(i2c: &'a mut I) -> Self {
        let mut p = Panel {
            i2c,
        };
        p.init();
        p
    }

    fn cmd(&mut self, c: u8) {
      // both writes in a single txn.
      let msg = [0x00, c];
      self.i2c.write(PANEL_ADDR, &msg).unwrap();
    }

    fn init(&mut self) {
      self.cmd(CMD_OFF);
      self.cmd(0xD5);
      self.cmd(0xD5); // Set display clock divide ratio/oscillator frequency
      self.cmd(0x80); 
      self.cmd(0xA8); // Set multiplex ratio (63)
      self.cmd(0x3F); 
      self.cmd(0xD3); // Set display offset
      self.cmd(0x00); 
      self.cmd(0x40); // Set display start line
      self.cmd(0xAD); // Charge pump setting
      self.cmd(0x8B); // Enable charge pump
      self.cmd(0x20); // Set Memory Addressing Mode
      self.cmd(0x02); // Page addressing mode
      self.cmd(0xA1); // Set segment re-map
      self.cmd(0xC8); // Set COM output scan direction
      self.cmd(0xDA); // Set COM pins hardware configuration
      self.cmd(0x12); 
      self.cmd(0x81); // Set contrast control
      self.cmd(0xCF); 
      self.cmd(0xD9); // Set pre-charge period
      self.cmd(0xF1); 
      self.cmd(0xDB); // Set VCOMH deselect level
      self.cmd(0x40); 
      self.cmd(0xA4); // Entire display on (resume)
      self.cmd(0xA6); // Set normal/inverse display (A6 = normal)
      self.cmd(0xAF); // Turn on display
    }

    pub fn draw(&mut self, display: &Framebuffer) {
        // a page is an 8 pixel tall column, so the 64 pixel tall display has
        // 8 pages.
        let page = 0;
        let mut page_msg = [
            0x00,
            0xb0 | page,
            0x02,
            0x10,
        ];
        let mut payload: [u8; 1 + 16] = [0; 17];
        payload[0] = 0x40;// Data stream (Co = 0, D/C# = 1)
        // col-major renderer:
        assert!(Framebuffer::is_rowmajor() == false);
        let buffer = display.buffer();
        for page in 0 .. 8 {
            page_msg[1] = 0xb0 | page;
            self.i2c.write(PANEL_ADDR, &page_msg);
            let page = page as usize;

            for x in (0 ..128).step_by(16) {
                for dx in 0 .. 16 {
                    let x = x + dx;
                    let y = page*8;
                    payload[1+dx as usize] = buffer[x*crate::app::COL_BYTES +page];
                }
                self.i2c.write(PANEL_ADDR, &payload);
            }
        }
    }
}

const PANEL_ADDR: u8 = 0x3c;
const CMD_OFF: u8 = 0xAE;
const CMD_ON: u8 = 0xAF;
