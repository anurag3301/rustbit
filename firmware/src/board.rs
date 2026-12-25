
use nrf52833_hal::{
    self as hal, gpio::{Floating, Input, Level, Pin, PullDown, PullUp}, pac,
};

use crate::display::LedPin;

pub struct Board{
    pub led_rows: [LedPin; 5],
    pub led_cols: [LedPin; 5],
    pub timer0: pac::TIMER0,
    pub timer1: pac::TIMER1,
    pub clock: pac::CLOCK,
    pub button_a: Pin<Input<Floating>>,
    pub button_b: Pin<Input<Floating>>,
    pub gpiote: pac::GPIOTE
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
            clock: p.CLOCK,
            button_a: port0.p0_14.into_floating_input().degrade(),
            button_b: port0.p0_23.into_floating_input().degrade(),
            gpiote: p.GPIOTE
        }
    }
}