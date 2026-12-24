#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;
use embedded_hal::{
    delay::DelayNs,
    digital::{InputPin, OutputPin},
};
use nrf52833_hal::{self as hal, gpio::Level, pac};

/// Blinks the top-left LED; hold button A to blink faster.
#[entry]
fn main() -> ! {
    let p = pac::Peripherals::take().unwrap();
    let port0 = hal::gpio::p0::Parts::new(p.P0);
    let mut timer = hal::Timer::new(p.TIMER0);

    // The LED matrix lights where a row is high and a column is low.
    let mut row1 = port0.p0_21.into_push_pull_output(Level::Low);
    let _col1 = port0.p0_28.into_push_pull_output(Level::Low);

    // Active low; the board has an external pull-up.
    let mut button_a = port0.p0_14.into_floating_input();

    defmt::info!("rustbit started");

    loop {
        let half_period_ms = if button_a.is_low().unwrap() { 100 } else { 500 };

        row1.set_high().unwrap();
        timer.delay_ms(half_period_ms);
        row1.set_low().unwrap();
        timer.delay_ms(half_period_ms);
        defmt::debug!("blink, half period {} ms", half_period_ms);
    }
}
