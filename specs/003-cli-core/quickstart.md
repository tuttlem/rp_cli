# Quickstart: CLI Core

This guide verifies the parser, registry, dispatch loop, result formatting, and
firmware integration boundary for the CLI core feature. It does not require the
full future built-in command inventory.

## 1. Prerequisites

Install:

- Rust toolchain with Cargo
- RP2350 RISC-V target support for firmware verification:

```bash
rustup target add riscv32imac-unknown-none-elf
```

- `picotool` if you want to run the firmware integration check
- A supported RP2350 board if you want the hardware integration check

## 2. Run CLI Core Host Tests

From the repository root:

```bash
cargo test -p cli
```

Expected:

- Parser tests cover empty input, whitespace normalization, and argument ordering
- Registry tests cover registered and unknown commands
- Runtime tests cover `ok` and `err: ...` formatting
- No RP2350, HAL, or USB dependencies are required for these tests

## 3. Build the Host CLI Crate

```bash
cargo build -p cli
```

Expected:

- The CLI core builds successfully on host
- The crate boundary remains free of embedded dependencies

## 4. Build Firmware Integration

```bash
cargo firmware-build
```

Expected:

- Firmware still builds for `riscv32imac-unknown-none-elf`
- The USB console no longer depends on a transport-only placeholder response

## 5. Optional Hardware Spot Check

Flash the firmware and open the console:

```bash
cargo firmware-run
cargo firmware-console
```

Expected:

- `rp>` still appears
- Entering a line is answered by the CLI core behavior rather than the previous
  transport-only placeholder path
- Unknown commands still return explicit `err: ...`

## 6. Deferred Work

The following remain intentionally deferred:

- Full built-in command inventory
- Rich `help` command behavior
- Additional transports such as UART
- Advanced parser syntax such as quoting and escaping
- Persistence-backed runtime state
