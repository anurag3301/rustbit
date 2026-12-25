#![no_std]
#![no_main]

mod display;
mod board;

use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;
use embedded_hal::{delay::DelayNs, digital::InputPin};
use nrf52833_hal::{
    self as hal, gpio, pac::{self, interrupt},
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
    let gpiote = hal::gpiote::Gpiote::new(board.gpiote);

    unsafe {
        pac::NVIC::unmask(pac::Interrupt::GPIOTE);
        pac::NVIC::unmask(pac::Interrupt::TIMER1);
    }

    gpiote.channel0().input_pin(&board.button_a)
        .hi_to_lo().enable_interrupt();
    gpiote.channel1().input_pin(&board.button_b)
        .hi_to_lo().enable_interrupt();

    DISPLAY.start(board.led_rows, board.led_cols, board.timer1);

    DISPLAY.show_bitmap(bitmap([
        b"##..#",
        b"##..#",
        b"##..#",
        b"##..#",
        b"##..#",
        ]));

    loop {
        DISPLAY.show_bitmap(Patterns::SMILE);
        delay.delay_ms(500);
        DISPLAY.show_bitmap(Patterns::SAD);
        // defmt::info!("State: {}", board.button_a.is_high());
        delay.delay_ms(500);
    }
}

#[interrupt]
fn TIMER1() {
    DISPLAY.on_interrupt();
}

#[interrupt]
fn GPIOTE(){
    let event_reg = unsafe{ &(*pac::GPIOTE::ptr()).events_in };

    if event_reg[0].read().bits() != 0{
        event_reg[0].reset();
        defmt::info!("BT A fuckers")
    }
    if event_reg[1].read().bits() != 0{
        event_reg[1].reset();
        defmt::info!("BT B fuckers")
    }
}