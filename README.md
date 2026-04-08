# rp_cli

`rp_cli` is a command-driven embedded runtime for the RP2350.

This repository currently provides the platform bring-up, the first USB CDC
console transport, and the initial CLI runtime core for the RP2350:

- `crates/firmware`: RP2350 firmware with LED blink plus a USB CDC console prompt
- `crates/cli`: host-buildable command runtime core with parser, registry, and dispatch boundaries

The current goal is to prove the workspace structure, RP2350 toolchain, linker
configuration, flash workflow, USB CDC enumeration, prompt behavior,
deterministic command-runtime behavior, and predictable reconnect handling on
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
- The device remains responsive while the LED continues blinking

## Verify Console Behavior

Type a complete line and press Enter.

Try:

```text
ping
```

Expected:

- The firmware remains responsive
- The console returns:

```text
ok
pong
```

- The `rp>` prompt returns for the next line

Try:

```text
help
```

Expected:

- The console lists the currently registered validation commands
- The output still begins with `ok`
- The `rp>` prompt returns for the next line

Try an unknown command such as:

```text
missing
```

Expected:

- The console returns an explicit `err: unknown command: missing`
- The `rp>` prompt returns for the next line

Close the terminal session and reopen it.

Expected:

- The device should boot the newly flashed firmware
- The board LED should blink in a visible, repeatable pattern
- The console should return to a usable `rp>` prompt without reflashing
- If the terminal disconnects, the device should continue running

## Intentionally Deferred

The following remain out of scope for the current USB CDC bring-up feature:

- `builtin-commands`
- Broad operational command inventory beyond the validation runtime commands
- Additional transports such as UART
