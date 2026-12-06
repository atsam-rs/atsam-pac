# Microchip/Atmel SAM4 PACs for Rust

This repository holds the Peripheral Access Crates (PAC) for various Microchip/Atmel `ATSAM` microcontrollers.

[![Build Status](https://github.com/atsam-rs/atsam-pac/workflows/Rust/badge.svg)](https://github.com/atsam-rs/atsam-pac/actions)

## ATSAM based MCUs currently supported by this repository

| Family   | Variant      | Source Package Version                                                             |
|----------|--------------|------------------------------------------------------------------------------------|
| ATSAM4E  | ATSAM4E8C    | [1.6.1 (2018-05-07)](https://keilpack.azureedge.net/pack/Keil.SAM4_DFP.1.6.1.pack) |
|          | ATSAM4E8E    |                                                                                    |
|          | ATSAM4E16C   |                                                                                    |
|          | ATSAM4E16E   |                                                                                    |
| ATSAM4L  | ATSAM4LC2A   | [1.6.1 (2018-05-07)](https://keilpack.azureedge.net/pack/Keil.SAM4_DFP.1.6.1.pack) |
|          | ATSAM4LC2B   |                                                                                    |
|          | ATSAM4LC2C   |                                                                                    |
|          | ATSAM4LC4A   |                                                                                    |
|          | ATSAM4LC4B   |                                                                                    |
|          | ATSAM4LC4C   |                                                                                    |
|          | ATSAM4LC8A   |                                                                                    |
|          | ATSAM4LC8B   |                                                                                    |
|          | ATSAM4LC8C   |                                                                                    |
|          | ATSAM4LS2A   |                                                                                    |
|          | ATSAM4LS2B   |                                                                                    |
|          | ATSAM4LS2C   |                                                                                    |
|          | ATSAM4LS4A   |                                                                                    |
|          | ATSAM4LS4B   |                                                                                    |
|          | ATSAM4LS4C   |                                                                                    |
|          | ATSAM4LS8A   |                                                                                    |
|          | ATSAM4LS8B   |                                                                                    |
|          | ATSAM4LS8C   |                                                                                    |
| ATSAM4N  | ATSAM4N8A    | [1.6.1 (2018-05-07)](https://keilpack.azureedge.net/pack/Keil.SAM4_DFP.1.6.1.pack) |
|          | ATSAM4N8B    |                                                                                    |
|          | ATSAM4N8C    |                                                                                    |
|          | ATSAM4N16B   |                                                                                    |
|          | ATSAM4N16C   |                                                                                    |
| ATSAM4S  | ATSAM4S2A    | [1.6.1 (2018-05-07)](https://keilpack.azureedge.net/pack/Keil.SAM4_DFP.1.6.1.pack) |
|          | ATSAM4S2B    |                                                                                    |
|          | ATSAM4S2C    |                                                                                    |
|          | ATSAM4S4A    |                                                                                    |
|          | ATSAM4S4B    |                                                                                    |
|          | ATSAM4S4C    |                                                                                    |
|          | ATSAM4S8B    |                                                                                    |
|          | ATSAM4S8C    |                                                                                    |
|          | ATSAM4S16B   |                                                                                    |
|          | ATSAM4S16C   |                                                                                    |
|          | ATSAM4SA16B  |                                                                                    |
|          | ATSAM4SA16C  |                                                                                    |
|          | ATSAM4SD16B  |                                                                                    |
|          | ATSAM4SD16C  |                                                                                    |
|          | ATSAM4SD32B  |                                                                                    |
|          | ATSAM4SD32C  |                                                                                    |
|          | ATSAM4SP32A  |                                                                                    |

## Shared SAM4E and SAM4L PACs

| PAC | Variants |
|-----|----------|
| [atsam4ec-pac](https://docs.rs/atsam4ec-pac) | ATSAM4E8C and ATSAM4E16C |
| [atsam4ee-pac](https://docs.rs/atsam4ee-pac) | ATSAM4E8E and ATSAM4E16E |
| [atsam4lc-pac](https://docs.rs/atsam4lc-pac) | All ATSAM4LC variants listed above |
| [atsam4ls-pac](https://docs.rs/atsam4ls-pac) | All ATSAM4LS variants listed above |

The grouped crates expose the shared register and interrupt API. Firmware
still needs the memory layout for the exact part.

## Dual-core SAM4 devices

Both Cortex-M4 cores can access the same device peripheral registers. Each PAC
uses the Core 0 SVD for the shared register and peripheral interrupt maps. Use
core-specific startup and memory configuration for each firmware image.

These PACs expose `Peripherals::steal()` as an unsafe operation. Firmware must
coordinate peripheral ownership across both cores so that no peripheral is
accessed through multiple handles.

SAM4CP support is pending corrected register data. The vendor SVDs describe the
PLC modem address as an SPI controller. See the [SAM4CP16B datasheet](https://ww1.microchip.com/downloads/aemDocuments/documents/OTH/ProductDocuments/DataSheets/doc43051K.pdf#page=42)
and the [SAM4CP16C datasheet](https://ww1.microchip.com/downloads/en/DeviceDoc/doc43080I.pdf#page=43).

| Family | Device PAC | Source Pack |
|--------|------------|-------------|
| ATSAM4C | [ATSAM4C16C](https://docs.rs/atsam4c16c-pac) | [Keil SAM4_DFP 1.6.2](https://www.keil.arm.com/packs/sam4_dfp-keil/versions/) |
|  | [ATSAM4C4C](https://docs.rs/atsam4c4c-pac) |  |
|  | [ATSAM4C8C](https://docs.rs/atsam4c8c-pac) |  |
| ATSAM4C32 | [ATSAM4C32C](https://docs.rs/atsam4c32c-pac) | [Keil SAM4_DFP 1.6.2](https://www.keil.arm.com/packs/sam4_dfp-keil/versions/) |
|  | [ATSAM4C32E](https://docs.rs/atsam4c32e-pac) |  |
| ATSAM4CM | [ATSAM4CMP16C](https://docs.rs/atsam4cmp16c-pac) | [Keil SAM4_DFP 1.6.2](https://www.keil.arm.com/packs/sam4_dfp-keil/versions/) |
|  | [ATSAM4CMP8C](https://docs.rs/atsam4cmp8c-pac) |  |
|  | [ATSAM4CMS16C](https://docs.rs/atsam4cms16c-pac) |  |
|  | [ATSAM4CMS4C](https://docs.rs/atsam4cms4c-pac) |  |
|  | [ATSAM4CMS8C](https://docs.rs/atsam4cms8c-pac) |  |
| ATSAM4CM32 | [ATSAM4CMP32C](https://docs.rs/atsam4cmp32c-pac) | [Keil SAM4_DFP 1.6.2](https://www.keil.arm.com/packs/sam4_dfp-keil/versions/) |
|  | [ATSAM4CMS32C](https://docs.rs/atsam4cms32c-pac) |  |

## Unmaintained / Deprecated

These pacs are handled by the excellent [atsamd-hal](https://crates.io/crates/atsamd-hal) crate.
The code has been removed from this repo.

| Family   | Variant      | Source Package Version                                                             |
|----------|--------------|------------------------------------------------------------------------------------|
| ATSAME51 | ATSAME51G18A | [3.4.98 (2021-02-08)](https://packs.download.microchip.com)                        |
|          | ATSAME51G19A |                                                                                    |
|          | ATSAME51J18A |                                                                                    |
|          | ATSAME51J19A |                                                                                    |
|          | ATSAME51J20A |                                                                                    |
|          | ATSAME51N19A |                                                                                    |
|          | ATSAME51N20A |                                                                                    |
| ATSAME53 | ATSAME53J18A | [3.4.79 (2021-02-08)](https://packs.download.microchip.com)                        |
|          | ATSAME53J19A |                                                                                    |
|          | ATSAME53J20A |                                                                                    |
|          | ATSAME53N19A |                                                                                    |
|          | ATSAME53N20A |                                                                                    |
| ATSAME54 | ATSAME54N19A | [3.5.87 (2021-02-03)](https://packs.download.microchip.com)                        |
|          | ATSAME54N20A |                                                                                    |
|          | ATSAME54P19A |                                                                                    |
|          | ATSAME54P20A |                                                                                    |

These pacs are handled by the excellent [atsamx7x-rust](https://crates.io/crates/atsamx7x-hal) crate.
The code has been removed from this repo.

| Family   | Variant      | Source Package Version                                                             |
|----------|--------------|------------------------------------------------------------------------------------|
| ATSAME70 | ATSAME70J19  | [4.5.86 (2021-01-27)](https://packs.download.microchip.com)                        |
|          | ATSAME70J19B |                                                                                    |
|          | ATSAME70J20  |                                                                                    |
|          | ATSAME70J20B |                                                                                    |
|          | ATSAME70J21  |                                                                                    |
|          | ATSAME70J21B |                                                                                    |
|          | ATSAME70N19  |                                                                                    |
|          | ATSAME70N19B |                                                                                    |
|          | ATSAME70N20  |                                                                                    |
|          | ATSAME70N20B |                                                                                    |
|          | ATSAME70N21  |                                                                                    |
|          | ATSAME70N21B |                                                                                    |
|          | ATSAME70Q19  |                                                                                    |
|          | ATSAME70Q19B |                                                                                    |
|          | ATSAME70Q20  |                                                                                    |
|          | ATSAME70Q20B |                                                                                    |
|          | ATSAME70Q21  |                                                                                    |
|          | ATSAME70Q21B |                                                                                    |

## License

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the
work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
