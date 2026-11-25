#![no_std]
#![no_main]

use metal_template_app as crt;
use cortex_m_rt::entry;
use core::fmt::Write;
use stm32f4xx_hal::{
    pac,
    rcc::Config,
    prelude::*,
    i2c,
};

use crt::app::Application;

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

const SERIAL_BAUD: u32 = 9600;

#[entry]
fn main() -> ! {
    let dev_p = pac::Peripherals::take().unwrap();
    let _core_p = cortex_m::Peripherals::take().unwrap();
    let mut rcc = dev_p.RCC.freeze(
        Config::hse(25.MHz()) // high speed external
            .sysclk(100.MHz())
            .i2s_clk(61440.kHz())
    );
    let gpioa = dev_p.GPIOA.split(&mut rcc);
    let gpiob = dev_p.GPIOB.split(&mut rcc);
    let gpioc = dev_p.GPIOC.split(&mut rcc);

    let mut app = crt::MainApp::new();
    let mut display = crt::app::Display::<{crt::FB_BYTES}>::new();
    let mut keys = crt::app::Keys::<{crt::N_KEYS}>::new();

    let mut led_pin = gpioc.pc13.into_push_pull_output();

    // Note: tx/rx UART are not connected to USB,
    // need a separate serial connector.
    let tx_pin = gpioa.pa9;
    let mut tx = dev_p.USART1.tx(
        tx_pin,
        SERIAL_BAUD.bps(),
        &mut rcc).unwrap();
    writeln!(tx, "Serial online!\r").unwrap();

    // panel via i2c
    let (i2c_scl, i2c_sda) = (gpiob.pb6, gpiob.pb7);
    let mut i2c = i2c::I2c::new(
        dev_p.I2C1,
        (i2c_scl, i2c_sda),
        i2c::Mode::Standard{frequency: 200.kHz()},
        &mut rcc,
    );
    let mut panel = crt::hw::panel::Panel::new(&mut i2c);


    let pa0 = gpioa.pa0.internal_pull_down(true);
    let pa1 = gpioa.pa1.internal_pull_down(true);
    let pa2 = gpioa.pa2.internal_pull_down(true);
    let pa3 = gpioa.pa3.internal_pull_down(true);

    led_pin.set_high();
    loop {
        keys.state[crt::keys::KEY_LEFT] = pa0.is_high();
        keys.state[crt::keys::KEY_DOWN] = pa1.is_high();
        keys.state[crt::keys::KEY_RIGHT] = pa2.is_high();
        keys.state[crt::keys::KEY_FORWARD] = pa3.is_high();

        app.update(&keys, &mut display);
        panel.draw::<{crt::PANEL_W}, {crt::PANEL_H}, {crt::FB_BYTES}>(&display);
    }
}
