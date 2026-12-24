# rustbit

Bare-metal Rust for the BBC micro:bit v2 (nRF52833, Cortex-M4F), built on
`nrf52833-hal` rather than the `microbit` board crate.

    cargo run              # build, flash, stream defmt logs (Ctrl-C to stop)
    cargo run --release
    DEFMT_LOG=trace cargo run

Needs [probe-rs](https://probe.rs). For raw registers, use `nrf52833_hal::pac`.

## Documentation

Pin table, schematic and datasheets: [docs/](docs/README.md).
