# Contract: Build, Flash, and Verify Workflow

This contract defines the developer-facing workflow that the Workspace Bring-Up
feature must provide. It is not a runtime CLI command contract.

## Preconditions

- Repository checkout contains the workspace root.
- Rust toolchain is installed.
- RP2350 RISC-V target support is installed.
- `picotool` is installed and available on `PATH`.
- A supported RP2350 board is connected and can be placed in the expected
  flashing state.

## Workspace Contract

The repository root must support:

```bash
cargo build -p cli
```

Expected result:

- Command exits successfully.
- Build does not require RP2350 target support.
- Build does not pull HAL, USB, firmware, HSM, crypto, protocol, or host-tool
  dependencies into `cli`.

## Firmware Build Contract

The repository root must support:

```bash
cargo firmware-build
```

Equivalent explicit command:

```bash
cargo build -p firmware --target riscv32imac-unknown-none-elf
```

Expected result:

- Command exits successfully when prerequisites are installed.
- Firmware artifact is produced for `riscv32imac-unknown-none-elf`.
- Failure due to missing target support is visible at the build stage, before
  flashing.

## Flash Contract

The repository root must support:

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

Expected result:

- Firmware builds if needed.
- `picotool` loads the firmware onto the connected device.
- Device exits flashing flow and boots the new firmware if the board and tool are
  in the expected state.

## Verification Contract

After flashing:

- The device resets or starts the new firmware.
- The board LED blinks in a visible, repeatable pattern.
- No USB CDC, serial console, command parser, command dispatch, command trait, or
  built-in command behavior is expected.

## Failure Contract

- If `cargo build -p cli` fails, the workspace or cli dependency boundary is not
  valid.
- If `cargo firmware-build` fails, the firmware target/linker/toolchain setup is
  not valid.
- If `cargo firmware-run` builds but cannot flash, the failure is in picotool,
  device connection, permissions, or flashing mode.
- If flashing succeeds but the LED does not blink, hardware bring-up is not
  verified.
