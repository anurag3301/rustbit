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
    let clocks = hal::Clocks::new(p.CLOCK).enable_ext_hfosc();
    let port0 = hal::gpio::p0::Parts::new(p.P0);
    let port1 = hal::gpio::p1::Parts::new(p.P1);
    let mut timer = hal::Timer::new(p.TIMER0);

    // The LED matrix lights where a row is high and a column is low.
    // Rows start low and columns high, so every LED is off.
    let mut rows = [
        port0.p0_21.into_push_pull_output(Level::Low).degrade(),
        port0.p0_22.into_push_pull_output(Level::Low).degrade(),
        port0.p0_15.into_push_pull_output(Level::Low).degrade(),
        port0.p0_24.into_push_pull_output(Level::Low).degrade(),
        port0.p0_19.into_push_pull_output(Level::Low).degrade(),
    ];
    let mut cols = [
        port0.p0_28.into_push_pull_output(Level::High).degrade(),
        port0.p0_11.into_push_pull_output(Level::High).degrade(),
        port0.p0_31.into_push_pull_output(Level::High).degrade(),
        port1.p1_05.into_push_pull_output(Level::High).degrade(),
        port0.p0_30.into_push_pull_output(Level::High).degrade(),
    ];

    loop {
        for i in 0..5 {
            for j in 0..5 {
                if(i==j){
                    rows[j].set_high().unwrap();
                }
                else{
                    rows[j].set_low().unwrap();
                }
            }
            for j in 0..5 {
                cols[j].set_low().unwrap();
                timer.delay_ms(100);
            }
            for j in 0..5 {
                cols[j].set_high().unwrap();
                timer.delay_ms(100);
            }
        }
    }
}
