# rustbit

Rust on the BBC micro:bit v2, plus a desktop app to go with it. They are two
separate Cargo projects, so run `cargo` from inside each folder.

## firmware/

Bare-metal Rust for the micro:bit v2 (nRF52833, Cortex-M4F), built on
`nrf52833-hal` rather than the `microbit` board crate.

    cd firmware
    cargo run              # build, flash, stream defmt logs (Ctrl-C to stop)
    cargo run --release
    DEFMT_LOG=trace cargo run

Needs [probe-rs](https://probe.rs). For raw registers, use `nrf52833_hal::pac`.

## desktop/

The desktop app. Only a placeholder so far.

    cd desktop
    cargo run

## Documentation

Pin table, schematic and datasheets: [docs/](docs/README.md).
