# Quickstart: Workspace Bring-Up

This guide verifies the rp_cli workspace, RP2350 firmware build, picotool flash
workflow, and LED blink behavior from a clean checkout. It does not implement or
exercise CLI parser, dispatch, command traits, USB CDC, serial console, or command
implementations.

## 1. Prerequisites

Install:

- Rust toolchain with Cargo
- RP2350 RISC-V target support:

```bash
rustup target add riscv32imac-unknown-none-elf
```

- `picotool` available on `PATH`
- Supported RP2350 board with an accessible board LED

## 2. Confirm Workspace Members

From the repository root:

```bash
cargo metadata --no-deps
```

Expected:

- Workspace includes `crates/cli`
- Workspace includes `crates/firmware`
- No unrelated `rp_hsm`, protocol, crypto, or host-tool crates are introduced

## 3. Build the Host CLI Scaffold

```bash
cargo build -p cli
```

Expected:

- Build succeeds on the host
- No RP2350 target support is required for this command
- No embedded HAL or USB dependency is required by `cli`

## 4. Build Firmware

Preferred alias:

```bash
cargo firmware-build
```

Equivalent explicit command:

```bash
cargo build -p firmware --target riscv32imac-unknown-none-elf
```

Expected:

- Firmware builds for `riscv32imac-unknown-none-elf`
- Linker script configuration is picked up automatically
- Failure here indicates toolchain, target, dependency, or linker setup issues

## 5. Flash Firmware

Put the RP2350 board into the expected flashing state if required by the board.

Preferred alias:

```bash
cargo firmware-run
```

Equivalent explicit command:

```bash
cargo run -p firmware --target riscv32imac-unknown-none-elf
```

Expected runner:

```bash
picotool load -u -v -x -t elf <firmware-elf>
```

Expected:

- Firmware builds if needed
- `picotool` loads the firmware
- Device exits flashing flow and boots the firmware

## 6. Verify LED Blink

Observe the board after flashing.

Expected:

- Device resets or starts the newly flashed firmware
- Board LED blinks in a visible, repeatable pattern
- No USB serial device, CLI prompt, parser, command dispatch, or command output is
  expected from this feature

## 7. Deferred Work

The following are intentionally deferred to later specs:

- `usb-cdc-console`
- `cli-core`
- `builtin-commands`
- CLI parser
- Command dispatch
- Command trait
- USB CDC
- Serial console
- Command implementations
