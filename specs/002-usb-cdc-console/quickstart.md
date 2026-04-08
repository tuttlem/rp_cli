# Quickstart: USB CDC Console

This guide verifies USB CDC enumeration, the `rp>` prompt, line-oriented input,
and reconnect behavior from a clean checkout. It does not implement or exercise
the future parser, command registry, dispatch, or built-in commands.

## 1. Prerequisites

Install:

- Rust toolchain with Cargo
- RP2350 RISC-V target support:

```bash
rustup target add riscv32imac-unknown-none-elf
```

- `picotool` available on `PATH`
- A standard host serial terminal such as `screen`, `minicom`, or `picocom`
- Supported RP2350 board connected over USB

## 2. Confirm Workspace Boundaries

From the repository root:

```bash
cargo build -p cli
```

Expected:

- The host `cli` crate builds successfully.
- No RP2350 target support is needed for this command alone.
- No HAL or USB dependencies have leaked into `cli`.

## 3. Build Firmware

Preferred alias:

```bash
cargo firmware-build
```

Equivalent explicit command:

```bash
cargo build -p firmware --target riscv32imac-unknown-none-elf
```

Expected:

- Firmware builds for `riscv32imac-unknown-none-elf`.
- USB CDC support is included in the firmware image.
- The existing RP2350 linker and runner configuration still works.

## 4. Flash Firmware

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

- `picotool` loads the firmware successfully.
- The board exits flashing mode and boots the new image.

## 5. Detect the USB CDC Device

After boot, locate the enumerated serial device on the host.

Examples:

```bash
ls /dev/ttyACM*
```

or on systems that expose a different serial naming pattern:

```bash
ls /dev/cu.*
```

Expected:

- A new USB CDC serial device appears after the firmware boots.
- If no device appears, USB enumeration failed and the feature is not verified.

## 6. Open the Console

Open the serial device with a standard terminal. Example using `screen`:

```bash
screen /dev/ttyACM0 115200
```

Expected:

- The session becomes active without reflashing.
- The firmware presents the `rp>` prompt.

## 7. Verify Line Input

Type a full line and press Enter.

Expected:

- The firmware remains responsive.
- The line is handled in order.
- The console returns a deterministic placeholder response because command
  execution is not implemented yet.
- The `rp>` prompt returns for the next line.

## 8. Verify Reconnect Behavior

Close the terminal session, then reopen it.

Expected:

- The device continues running while the host session is closed.
- Reopening the terminal returns the console to a usable `rp>` prompt state
  without reflashing.

## 9. Deferred Work

The following are intentionally deferred to later specs:

- `cli-core`
- `builtin-commands`
- Parser implementation
- Command registry and dispatch
- Real command execution and help output
- Additional transports such as UART
