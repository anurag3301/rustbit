# micro:bit v2.21 reference documents

Start with the nRF52833 Product Specification for peripherals, the schematic
for wiring, and the Cortex-M4 user guide for core features (NVIC, SysTick).

## Files

| File | Use it for | Source |
|---|---|---|
| [`chip/nRF52833_PS_v1.7.pdf`](chip/nRF52833_PS_v1.7.pdf) | Datasheet and register manual for the chip | [Nordic](https://www.nordicsemi.com/Products/nRF52833/Downloads) |
| [`chip/nRF52833_Rev_1_Errata_v1.6.pdf`](chip/nRF52833_Rev_1_Errata_v1.6.pdf) | Chip bugs and workarounds, **revision 1 (this board)** | same |
| [`chip/nRF52833_Rev_2_Errata_v1.4.pdf`](chip/nRF52833_Rev_2_Errata_v1.4.pdf) | The same for revision 2 | same |
| [`chip/nrf52833.svd`](chip/nrf52833.svd) | Every register and bitfield, machine-readable; debuggers can load it | [Nordic nrfx 3.12.0](https://github.com/NordicSemiconductor/nrfx/blob/v3.12.0/mdk/nrf52833.svd) |
| [`arm/cortex-m4-generic-user-guide.pdf`](arm/cortex-m4-generic-user-guide.pdf) | Instructions, interrupts, SysTick, faults, FPU | [Arm](https://documentation-service.arm.com/static/5f2ac4ab60a93e65927bbdbf) |
| [`arm/cortex-m4-technical-reference-manual.pdf`](arm/cortex-m4-technical-reference-manual.pdf) | Core details, instruction timing (r0p1) | [Santa Clara University copy](https://www.cse.scu.edu/~dlewis/book3/docs/Cortex-M4%20Proc%20Tech%20Ref%20Manual.pdf) |
| [`arm/armv7-m-architecture-reference-manual.pdf`](arm/armv7-m-architecture-reference-manual.pdf) | The full architecture, when the guide isn't enough | [Arm](https://documentation-service.arm.com/static/606dc36485368c4c2b1bf62f) |
| [`board/schematic-v2.21.pdf`](board/schematic-v2.21.pdf) | How everything is wired | [micro:bit](https://github.com/microbit-foundation/microbit-v2-hardware) |
| [`board/bill-of-materials-v2.21.csv`](board/bill-of-materials-v2.21.csv) | Exact part numbers | same |
| [`board/component-placement-v2.pdf`](board/component-placement-v2.pdf) | Where parts sit on the board | [micro:bit](https://tech.microbit.org/hardware/schematic/) |
| [`parts/lsm303agr-motion-sensor.pdf`](parts/lsm303agr-motion-sensor.pdf) | Accelerometer and magnetometer registers | [ST](https://www.st.com/resource/en/datasheet/lsm303agr.pdf) |
| [`parts/ncp114-voltage-regulator.pdf`](parts/ncp114-voltage-regulator.pdf) | 3.3 V supply limits | [onsemi](https://www.onsemi.com/pdf/datasheet/ncp114-d.pdf) |

To check a board's chip revision, run
`probe-rs read --chip nRF52833_xxAA b32 0x10000104 1`: `41414130` (`AAA0`) is
revision 1, `41414230` (`AAB0`) is revision 2.

The microphone is a Knowles SPU0410LR5H-QB-7 (analog output, on P0.05); its
datasheet could not be downloaded.

HAL and register API docs, offline (from `firmware/`): `cargo doc --open -p nrf52833-hal`

## Pins

| Function | Pins |
|---|---|
| LED rows 1-5 | P0.21, P0.22, P0.15, P0.24, P0.19 |
| LED columns 1-5 | P0.28, P0.11, P0.31, P1.05, P0.30 |
| Buttons A, B | P0.14, P0.23 (active low) |
| Touch logo | P1.04 |
| Speaker | P0.00 |
| Microphone | signal P0.05, power P0.20 |
| Internal I2C | SCL P0.08, SDA P0.16, interrupt P0.25 (active low) |
| UART to USB | chip TX P0.06, chip RX P1.08 |
| Edge 0, 1, 2 | P0.02, P0.03, P0.04 |
| Edge 8, 9, 12, 16 | P0.10, P0.09, P0.12, P1.02 |
| Edge SPI | SCK P0.17 (13), MISO P0.01 (14), MOSI P0.13 (15) |
| Edge I2C | SCL P0.26 (19), SDA P1.00 (20) |

The schematic names the UART lines from the USB chip's side, so its
`UART_INT_RX` is the nRF52833's TX. Edge pins 3, 4, 6, 7 and 10 are shared with
the LED columns, and 5 and 11 with the buttons.

Source: [tech.microbit.org](https://tech.microbit.org/hardware/schematic/)
