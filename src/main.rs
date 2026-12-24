#![no_std]
#![no_main]

mod display;

use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;
use embedded_hal::delay::DelayNs;
use nrf52833_hal::{
    self as hal,
    gpio::Level,
    pac::{self, interrupt},
};

use display::SharedDisplay;

static DISPLAY: SharedDisplay<pac::TIMER1> = SharedDisplay::new();

#[entry]
fn main() -> ! {
    let p = pac::Peripherals::take().unwrap();
    let _clocks = hal::Clocks::new(p.CLOCK).enable_ext_hfosc();
    let port0 = hal::gpio::p0::Parts::new(p.P0);
    let port1 = hal::gpio::p1::Parts::new(p.P1);
    let mut timer = hal::Timer::new(p.TIMER0);

    // all led starts off
    let rows = [
        port0.p0_21.into_push_pull_output(Level::Low).degrade(),
        port0.p0_22.into_push_pull_output(Level::Low).degrade(),
        port0.p0_15.into_push_pull_output(Level::Low).degrade(),
        port0.p0_24.into_push_pull_output(Level::Low).degrade(),
        port0.p0_19.into_push_pull_output(Level::Low).degrade(),
    ];
    let cols = [
        port0.p0_28.into_push_pull_output(Level::High).degrade(),
        port0.p0_11.into_push_pull_output(Level::High).degrade(),
        port0.p0_31.into_push_pull_output(Level::High).degrade(),
        port1.p1_05.into_push_pull_output(Level::High).degrade(),
        port0.p0_30.into_push_pull_output(Level::High).degrade(),
    ];

    DISPLAY.start(rows, cols, p.TIMER1);

    for i in 0..5 {
        DISPLAY.set_led(i, i, true);
        DISPLAY.set_led(i, 4 - i, true);
    }

    loop {
        DISPLAY.set_led(0, 2, true);
        timer.delay_ms(500);
        DISPLAY.set_led(0, 2, false);
        timer.delay_ms(500);
    }
}

#[interrupt]
fn TIMER1() {
    DISPLAY.on_interrupt();
}
