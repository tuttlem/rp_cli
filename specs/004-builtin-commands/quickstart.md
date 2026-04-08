# Quickstart: Builtin Commands

## Prerequisites

- Rust toolchain installed with the existing RP2350 target support
- `picotool` installed for flashing
- Access to the RP2350 board over USB

## Host Verification

1. Run the CLI core tests:
   ```bash
   cargo test -p cli
   ```
2. Confirm the host-buildable crate still compiles:
   ```bash
   cargo build -p cli
   ```

## Firmware Build Verification

1. Build the firmware for the RP2350 target:
   ```bash
   cargo firmware-build
   ```
2. Optionally run the explicit target build:
   ```bash
   cargo build -p firmware --target riscv32imac-unknown-none-elf
   ```

## Hardware Verification

1. Flash the firmware:
   ```bash
   cargo firmware-run
   ```
2. Connect to the USB CDC console:
   ```bash
   cargo firmware-console
   ```
3. Verify command behavior:
   ```text
   help
   sys
   led status
   led on
   led status
   led off
   led status
   ```
4. Confirm expected results:
- `help` returns `ok` and lists `help`, `sys`, and `led`
- `sys` returns `ok` and the defined fixed status fields
- `led on` and `led off` return `ok`
- `led status` reports the same LED state that is physically observable on the board
- invalid usage such as `help extra` or `led blink` returns `err: ...`

## Deferred Scope

- Interactive line editing or backspace semantics
- Additional builtin commands beyond `help`, `sys`, and `led`
- Broader diagnostics, timing counters, or USB metadata in `sys`
