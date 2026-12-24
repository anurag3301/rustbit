use core::cell::RefCell;

use cortex_m::interrupt::{Mutex, free};
use embedded_hal::digital::OutputPin;
use nrf52833_hal::{
    Timer,
    gpio::{Output, Pin, PushPull},
    pac,
    timer::{Instance, Periodic},
};

pub type LedPin = Pin<Output<PushPull>>;

const ROW_TIME_US: u32 = 2_000;

struct Display<T> {
    rows: [LedPin; 5],
    cols: [LedPin; 5],
    leds: [[bool; 5]; 5],
    current_row: usize,
    timer: Timer<T, Periodic>,
}

impl<T> Display<T> {
    // Turns off the current row and lights the next one.
    fn next_row(&mut self) {
        self.rows[self.current_row].set_low().unwrap();
        self.current_row = (self.current_row + 1) % self.rows.len();

        for (col, &on) in self.cols.iter_mut().zip(&self.leds[self.current_row]) {
            // Columns are active low.
            col.set_state((!on).into()).unwrap();
        }
        self.rows[self.current_row].set_high().unwrap();
    }
}

/// Holds the display so `main` and the timer interrupt can share it.
pub struct SharedDisplay<T> {
    inner: Mutex<RefCell<Option<Display<T>>>>,
}

impl<T: Instance> SharedDisplay<T> {
    pub const fn new() -> Self {
        Self {
            inner: Mutex::new(RefCell::new(None)),
        }
    }

    pub fn start(&self, rows: [LedPin; 5], cols: [LedPin; 5], timer: T) {
        let mut timer = Timer::periodic(timer);
        timer.enable_interrupt();
        timer.start(ROW_TIME_US);

        let display = Display {
            rows,
            cols,
            leds: [[false; 5]; 5],
            current_row: 0,
            timer,
        };
        free(|cs| self.inner.borrow(cs).replace(Some(display)));

        unsafe { pac::NVIC::unmask(T::INTERRUPT) };
    }

    pub fn set_led(&self, row: usize, col: usize, on: bool) {
        self.with(|display| display.leds[row][col] = on);
    }

    pub fn on_interrupt(&self) {
        self.with(|display| {
            display.timer.reset_event();
            display.next_row();
        });
    }

    fn with(&self, f: impl FnOnce(&mut Display<T>)) {
        free(|cs| {
            if let Some(display) = self.inner.borrow(cs).borrow_mut().as_mut() {
                f(display);
            }
        });
    }
}
