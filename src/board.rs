
use nrf52833_hal::{
    self as hal,
    pac,
    gpio::Level,
};

use crate::display::LedPin;

pub struct Board{
    pub led_rows: [LedPin; 5],
    pub led_cols: [LedPin; 5],
    pub timer0: pac::TIMER0,
    pub timer1: pac::TIMER1,
    pub clock: pac::CLOCK,
}

impl Board{
    pub fn new(p: pac::Peripherals) -> Self {
        let port0 = hal::gpio::p0::Parts::new(p.P0);
        let port1 = hal::gpio::p1::Parts::new(p.P1);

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

        Self { 
            led_rows: rows, 
            led_cols: cols, 
            timer0: p.TIMER0,
            timer1: p.TIMER1,
            clock: p.CLOCK
        }
    }
}