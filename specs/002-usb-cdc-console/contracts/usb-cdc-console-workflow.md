# Contract: USB CDC Console Workflow

This contract defines the developer-facing workflow and observable console
behavior for the USB CDC Console feature. It is not the final command grammar
contract for rp_cli.

## Preconditions

- Repository checkout contains the workspace root.
- Rust toolchain is installed.
- RP2350 RISC-V target support is installed.
- `picotool` is installed and available on `PATH`.
- A standard host serial terminal is available.
- A supported RP2350 board is connected over USB.

## Build Contract

The repository root must support:

```bash
cargo build -p cli
```

and:

```bash
cargo firmware-build
```

Equivalent explicit firmware build:

```bash
cargo build -p firmware --target riscv32imac-unknown-none-elf
```

Expected result:

- `cli` builds on host without RP2350, HAL, or USB dependencies.
- Firmware builds successfully for `riscv32imac-unknown-none-elf`.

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

- The firmware is loaded onto the RP2350.
- The board boots the new image after flashing.

## USB Enumeration Contract

After the firmware boots:

- The host can detect a USB CDC serial device for the board.
- Enumeration failure is visible as the absence of a usable CDC device node on
  the host.
- Existing flash reliability from workspace bring-up remains intact.

## Prompt Contract

When the host opens the USB CDC terminal session:

- The console reaches a usable state without reflashing.
- The firmware emits the prompt `rp>`.
- Prompt display is repeatable across reconnects.

## Line Input Contract

When the operator enters a complete line:

- Input is consumed in the order received.
- Partial lines do not corrupt subsequent input.
- The firmware returns a deterministic placeholder response indicating that the
  command runtime is not implemented yet.
- The prompt returns for the next line.

## Reconnect Contract

When the terminal session closes and later reopens:

- The device keeps running.
- The USB console returns to a usable prompt state.
- Reconnect does not require reflashing or rebooting the board.

## Failure Contract

- If `cargo build -p cli` fails, the crate boundary has regressed.
- If firmware builds but no CDC device appears, USB enumeration or firmware USB
  setup is not valid.
- If the device enumerates but no `rp>` prompt appears after opening the terminal,
  session activation or prompt handling is not valid.
- If reconnect requires reflashing or reset, reconnect handling is not valid.
