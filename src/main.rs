#![no_std]
#![no_main]

mod display;
mod board;

use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;
use embedded_hal::{delay::DelayNs, digital::InputPin};
use nrf52833_hal::{
    self as hal,
    pac::{self, interrupt},
};

use display::{Patterns, SharedDisplay, bitmap};
use board::{Board};

static DISPLAY: SharedDisplay<pac::TIMER1> = SharedDisplay::new();

#[entry]
fn main() -> ! {
    defmt::info!("started");
    let p = pac::Peripherals::take().unwrap();
    let mut board = Board::new(p);
    let _clock = hal::Clocks::new(board.clock).enable_ext_hfosc();
    let mut delay = hal::Timer::new(board.timer0);

    DISPLAY.start(board.led_rows, board.led_cols, board.timer1);

    DISPLAY.show_bitmap(bitmap([
        b"##..#",
        b"##..#",
        b"##..#",
        b"##..#",
        b"##..#",
        ]));

    loop {
        // DISPLAY.show_bitmap(Patterns::SMILE);
        // timer.delay_ms(500);
        // DISPLAY.show_bitmap(Patterns::SAD);
        defmt::info!("State: {}", board.button_a.is_high());
        delay.delay_ms(50);
    }
}

#[interrupt]
fn TIMER1() {
    DISPLAY.on_interrupt();
}
