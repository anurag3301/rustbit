# rustbit

Bare-metal Rust for the BBC micro:bit v2 (nRF52833, Cortex-M4F), built on
`nrf52833-hal` rather than the `microbit` board crate.

    cargo run              # build, flash, stream defmt logs (Ctrl-C to stop)
    cargo run --release
    DEFMT_LOG=trace cargo run

Needs [probe-rs](https://probe.rs). For raw registers, use `nrf52833_hal::pac`.

## Pins

| Function         | Pins                                      |
|------------------|-------------------------------------------|
| LED rows 1-5     | P0.21, P0.22, P0.15, P0.24, P0.19         |
| LED columns 1-5  | P0.28, P0.11, P0.31, P1.05, P0.30         |
| Buttons A / B    | P0.14 / P0.23 (active low)                |
| Speaker          | P0.00                                     |
| Internal I2C     | SCL P0.08, SDA P0.16 (motion sensor)      |
| UART to USB      | TX P0.06, RX P1.08                        |
