# rp_cli

`rp_cli` is a command-driven embedded runtime for the RP2350.

This repository currently provides the platform bring-up, the first USB CDC
console transport, and the initial CLI runtime core for the RP2350:

- `crates/firmware`: RP2350 firmware with a USB CDC console prompt and command-controlled board LED
- `crates/cli`: `no_std` command runtime core with parser, registry, builtin commands, and dispatch boundaries

The current goal is to prove the workspace structure, RP2350 toolchain, linker
configuration, flash workflow, USB CDC enumeration, prompt behavior,
deterministic builtin-command behavior, and predictable reconnect handling on
hardware.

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
- A standard host serial terminal such as `screen`, `minicom`, or `picocom`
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

## Continuous Integration And Releases

GitHub Actions now builds the project automatically:

- pushes and pull requests run host CLI tests plus the RP2350 firmware build
- pushing a tag that matches `v*` creates a GitHub Release and uploads the release firmware ELF plus a SHA-256 file

Example release tag:

```bash
git tag v0.1.0
git push origin master --tags
```

## Detect the USB CDC Device

After flashing and boot:

```bash
ls /dev/ttyACM*
```

or on systems that expose `cu.*` serial devices:

```bash
ls /dev/cu.*
```

Expected:

- A USB CDC serial device appears for the board
- If no device appears, USB enumeration is not working

## Open the Console

Preferred alias:

```bash
cargo firmware-console
```

Override the serial device if needed:

```bash
RP_CLI_TTY=/dev/ttyACM1 cargo firmware-console
```

Equivalent explicit command using `picocom`:

```bash
picocom --echo -b 115200 /dev/ttyACM0
```

Alternative using `screen`:

```bash
screen /dev/ttyACM0 115200
```

Expected:

- Opening the terminal presents the `rp>` prompt
- The device remains responsive while the LED waits for command-driven state changes

## Verify Console Behavior

Type a complete line and press Enter.

Try:

```text
help
```

Expected:

- The console lists the builtin commands
- The output begins with `ok`
- The `rp>` prompt returns for the next line

Try:

```text
sys
```

Expected:

- The console returns:

```text
ok
runtime: rp_cli
transport: usb-cdc
led: off
```

- Field order remains stable across repeated runs

Try:

```text
led status
led on
led status
led off
led status
```

Expected:

- `led status` returns `ok` plus `on` or `off`
- `led on` and `led off` return `ok`
- The physical board LED matches the reported state

Try an invalid command such as:

```text
missing
```

Expected:

- The console returns an explicit `err: unknown command: missing`
- The `rp>` prompt returns for the next line

Close the terminal session and reopen it.

Expected:

- The device should boot the newly flashed firmware
- The console should return to a usable `rp>` prompt without reflashing
- If the terminal disconnects, the device should continue running

## Intentionally Deferred

The following remain out of scope for the current builtin-command feature:

- Interactive line editing or backspace semantics
- Broad operational command inventory beyond `help`, `sys`, and `led`
- Additional transports such as UART
