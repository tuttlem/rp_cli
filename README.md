# rp_cli

`rp_cli` is a command-driven embedded runtime for the RP2350.

This repository is currently in workspace bring-up. It is intentionally limited to:

- `crates/firmware`: RP2350 firmware for board bring-up and LED blink validation
- `crates/cli`: host-buildable scaffold for the future platform-agnostic command runtime

The current goal is to prove the workspace structure, RP2350 toolchain, linker
configuration, flash workflow, and predictable LED blink behavior on hardware.

## Repository Layout

```text
Cargo.toml
.cargo/config.toml
crates/
├── cli/
└── firmware/
```

## Supported Bring-Up Assumption

The firmware assumes an RP2350 board with a board LED available on GPIO25, matching
the known-good reference workflow used during planning.

## Prerequisites

- Rust toolchain with Cargo
- RP2350 RISC-V target support:

```bash
rustup target add riscv32imac-unknown-none-elf
```

- `picotool` available on `PATH`
- A supported RP2350 board connected and ready for the expected flashing flow

## Confirm Workspace Members

```bash
cargo metadata --no-deps
```

Expected:

- Workspace includes `crates/cli`
- Workspace includes `crates/firmware`

## Build the Host CLI Scaffold

```bash
cargo build -p cli
```

Expected:

- The crate builds on host
- No RP2350, HAL, USB, HSM, crypto, protocol, or host-tool dependency leaks into `cli`

## Build Firmware

Preferred alias:

```bash
cargo firmware-build
```

Equivalent explicit command:

```bash
cargo build -p firmware --target riscv32imac-unknown-none-elf
```

## Flash Firmware

Preferred alias:

```bash
cargo firmware-run
```

Equivalent explicit command:

```bash
cargo run -p firmware --target riscv32imac-unknown-none-elf
```

Expected runner behavior:

```bash
picotool load -u -v -x -t elf <firmware-elf>
```

## Verify Bring-Up

After flashing:

- The device should boot the newly flashed firmware
- The board LED should blink in a visible, repeatable pattern

## Intentionally Deferred

The following are out of scope for this workspace bring-up feature:

- `usb-cdc-console`
- `cli-core`
- `builtin-commands`
- CLI parser
- Command dispatch
- Command trait
- USB CDC
- Serial console
- Command implementations
