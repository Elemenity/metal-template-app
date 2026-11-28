// The keypad uses two shift registers to support reading the state of the 16
// buttons simultaneously.
//
// Example usage:
//
//  // Keypad GPIO Configuration
//  // Shift register 1.out GPIO:
//  let mut btns_outlo = gpioa.pa15.into_input();
//  // Shift register 2.out GPIO:
//  let mut btns_outhi = gpiob.pb3.into_input();
//  // Shared shift register clk GPIO:
//  let mut btns_clk = gpiob.pb8.into_push_pull_output();
//  // Shared shift register shift_nload GPIO
//  let mut btns_shiftnload = gpiob.pb9.into_push_pull_output();
//
//  let mut delay = core_p.SYST.delay(&rcc.clocks);
//  let mut io_scanner = Scanner::new(
//      btns_clk,
//      btns_shiftnload,
//      btns_outlo,
//      btns_outhi,
//  );
//
//  // Read the key state (ex: in the main loop)
//  io_scanner.read(&mut delay, &mut keys.state);

// the two shift registers follow the same pattern,
// regarding which bit maps to which button.
const PINS: [usize; 8] = [
    // Ordered from MSB(first bit out) to lsb.
    // Number indicates which btn it represents.
    // These are the btns on shift register 1. Shift
    // register 2 buttons are the same order but +8.
    1,0,4,5,6,7,3,2
];

// out_lo covers [0,7], out_hi=[8,15]
pub struct Scanner<
    CLK: embedded_hal::digital::OutputPin,
    SHIFT: embedded_hal::digital::OutputPin,
    OUT_LO: stm32f4xx_hal::gpio::ReadPin,
    OUT_HI: stm32f4xx_hal::gpio::ReadPin,
> {
    clk: CLK,
    shift_nload: SHIFT,
    out_lo: OUT_LO,
    out_hi: OUT_HI,
}

impl<
    CLK: embedded_hal::digital::OutputPin,
    SHIFT: embedded_hal::digital::OutputPin,
    OUT_LO: stm32f4xx_hal::gpio::ReadPin,
    OUT_HI: stm32f4xx_hal::gpio::ReadPin,
> Scanner<CLK, SHIFT, OUT_LO, OUT_HI> {
    pub fn new(clk: CLK, shift_nload: SHIFT,
  out_lo: OUT_LO, out_hi: OUT_HI) -> Self {
      Self {
          clk,
          shift_nload,
          out_lo,
          out_hi
      }
  }

  fn sleep<
    DELAY: embedded_hal::delay::DelayNs,
    >(delay: &mut DELAY) {
        delay.delay_us(10);
  }

  fn shift_load<
    DELAY: embedded_hal::delay::DelayNs,
    >(&mut self, delay: &mut DELAY) {
      // latch values on the shift registers.
      self.shift_nload.set_high(); Self::sleep(delay);
      self.shift_nload.set_low(); Self::sleep(delay);
      self.shift_nload.set_high(); Self::sleep(delay);
  }

  fn shift_shift<
    DELAY: embedded_hal::delay::DelayNs,
  >(&mut self, delay: &mut DELAY) {
      self.clk.set_low(); Self::sleep(delay);
      self.clk.set_high(); Self::sleep(delay);
  }

  pub fn read<
    DELAY: embedded_hal::delay::DelayNs,
    >(&mut self, delay: &mut DELAY, keys: &mut[bool; 16]) {
        self.shift_load(delay);
        for (i, v) in PINS.iter().enumerate() {
            let offset = i;
            let position = *v;
            let lo: bool = self.out_lo.is_high();
            let hi: bool = self.out_hi.is_high();
            keys[position] = lo;
            keys[position + 8] = hi;
            self.shift_shift(delay);
        }
  }

}
