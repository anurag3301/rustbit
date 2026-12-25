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

/// One image, as `[row][col]`; `true` is lit.
pub type Bitmap = [[bool; 5]; 5];

const ROW_TIME_US: u32 = 2_000;

struct Display<T> {
    rows: [LedPin; 5],
    cols: [LedPin; 5],
    leds: Bitmap,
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

    pub fn show_bitmap(&self, bitmap: Bitmap) {
        self.with(|display| display.leds = bitmap);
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

// Ready-made images
pub struct Patterns;

#[allow(dead_code)] // Not every program uses every icon.
#[rustfmt::skip]
impl Patterns {
    pub const HEART: Bitmap = bitmap([
        b".#.#.",
        b"#####",
        b"#####",
        b".###.",
        b"..#..",
    ]);

    pub const SMALL_HEART: Bitmap = bitmap([
        b".....",
        b".#.#.",
        b".###.",
        b"..#..",
        b".....",
    ]);

    pub const SMILE: Bitmap = bitmap([
        b".....",
        b".#.#.",
        b".....",
        b"#...#",
        b".###.",
    ]);

    pub const SAD: Bitmap = bitmap([
        b".....",
        b".#.#.",
        b".....",
        b".###.",
        b"#...#",
    ]);

    pub const SURPRISED: Bitmap = bitmap([
        b".#.#.",
        b".....",
        b"..#..",
        b".#.#.",
        b"..#..",
    ]);

    pub const ASLEEP: Bitmap = bitmap([
        b".....",
        b"##.##",
        b".....",
        b".###.",
        b".....",
    ]);

    pub const CHECK: Bitmap = bitmap([
        b".....",
        b"....#",
        b"...#.",
        b"#.#..",
        b".#...",
    ]);

    pub const CROSS: Bitmap = bitmap([
        b"#...#",
        b".#.#.",
        b"..#..",
        b".#.#.",
        b"#...#",
    ]);

    pub const ARROW_UP: Bitmap = bitmap([
        b"..#..",
        b".###.",
        b"#.#.#",
        b"..#..",
        b"..#..",
    ]);

    pub const ARROW_DOWN: Bitmap = bitmap([
        b"..#..",
        b"..#..",
        b"#.#.#",
        b".###.",
        b"..#..",
    ]);

    pub const ARROW_LEFT: Bitmap = bitmap([
        b"..#..",
        b".#...",
        b"#####",
        b".#...",
        b"..#..",
    ]);

    pub const ARROW_RIGHT: Bitmap = bitmap([
        b"..#..",
        b"...#.",
        b"#####",
        b"...#.",
        b"..#..",
    ]);

    pub const DIAMOND: Bitmap = bitmap([
        b"..#..",
        b".#.#.",
        b"#...#",
        b".#.#.",
        b"..#..",
    ]);

    pub const SQUARE: Bitmap = bitmap([
        b"#####",
        b"#...#",
        b"#...#",
        b"#...#",
        b"#####",
    ]);

    pub const CHESSBOARD: Bitmap = bitmap([
        b"#.#.#",
        b".#.#.",
        b"#.#.#",
        b".#.#.",
        b"#.#.#",
    ]);

    pub const MUSIC_NOTE: Bitmap = bitmap([
        b"..#..",
        b"..##.",
        b"..#.#",
        b"###..",
        b"###..",
    ]);

    pub const HOUSE: Bitmap = bitmap([
        b"..#..",
        b".###.",
        b"#####",
        b".###.",
        b".#.#.",
    ]);

    pub const SKULL: Bitmap = bitmap([
        b".###.",
        b"#.#.#",
        b"#####",
        b".###.",
        b".###.",
    ]);

    pub const GHOST: Bitmap = bitmap([
        b".###.",
        b"#.#.#",
        b"#####",
        b"#####",
        b"#.#.#",
    ]);

    pub const DUCK: Bitmap = bitmap([
        b".##..",
        b"###..",
        b".####",
        b".###.",
        b".....",
    ]);

    pub const STICK_FIGURE: Bitmap = bitmap([
        b"..#..",
        b"#####",
        b"..#..",
        b".#.#.",
        b"#...#",
    ]);

    pub const BLANK: Bitmap = bitmap([
        b".....",
        b".....",
        b".....",
        b".....",
        b".....",
    ]);

    pub const FULL: Bitmap = bitmap([
        b"#####",
        b"#####",
        b"#####",
        b"#####",
        b"#####",
    ]);
}

// Turns a drawing into a bitmap at compile time: `#` is lit, `.` is off.
pub const fn bitmap(rows: [&[u8; 5]; 5]) -> Bitmap {
    let mut leds = [[false; 5]; 5];
    let mut row = 0;
    while row < 5 {
        let mut col = 0;
        while col < 5 {
            leds[row][col] = match rows[row][col] {
                b'#' => true,
                b'.' => false,
                _ => panic!("use only '#' and '.'"),
            };
            col += 1;
        }
        row += 1;
    }
    leds
}
