# Data Model: Workspace Bring-Up

This feature has no persistent runtime data model. The relevant entities are
repository structure, crate boundaries, and the developer workflow.

## Entity: Workspace

**Fields**

- `root_manifest`: `Cargo.toml` at repository root
- `members`: `crates/firmware`, `crates/cli`
- `edition`: Rust 2024 shared by workspace members
- `profiles`: embedded-friendly panic/optimization settings where applicable

**Relationships**

- Owns `FirmwareCrate`
- Owns `CliCrate`
- Owns `CargoConfig`

**Validation Rules**

- MUST declare exactly the firmware and cli members for this feature.
- MUST NOT retain the current root package as the primary application crate.
- MUST allow `cargo build -p cli` from the repository root.
- MUST allow firmware build commands from the repository root.

## Entity: CliCrate

**Fields**

- `path`: `crates/cli`
- `crate_type`: library
- `dependencies`: none or host-safe dependencies only
- `public_content`: minimal placeholder only

**Relationships**

- Member of `Workspace`
- Future owner of parser, command trait, and dispatch in later specs

**Validation Rules**

- MUST build on host.
- MUST NOT depend on RP2350, HAL, USB, or firmware-only crates.
- MUST NOT implement parser, command dispatch, command trait, serial console, USB
  CDC, or command implementations in this feature.

## Entity: FirmwareCrate

**Fields**

- `path`: `crates/firmware`
- `crate_type`: binary
- `target`: `riscv32imac-unknown-none-elf`
- `entrypoint`: minimal firmware main
- `behavior`: visible LED blink loop
- `linker_assets`: `memory.x`, `rp235x_riscv.x`, build script support

**Relationships**

- Member of `Workspace`
- Uses `CargoConfig`
- Produces `FirmwareImage`

**Validation Rules**

- MUST build for the RP2350 RISC-V target.
- MUST initialize the board sufficiently to blink the LED.
- MUST NOT import HSM logic, cryptographic abstractions, protocol code, host
  tools, USB CDC, serial console, or CLI runtime logic.
- MUST keep bring-up code minimal and readable.

## Entity: CargoConfig

**Fields**

- `path`: `.cargo/config.toml`
- `aliases`: `firmware-build`, `firmware-run`
- `target`: `riscv32imac-unknown-none-elf`
- `rustflags`: linker arguments for RP2350 RISC-V
- `runner`: `picotool load -u -v -x -t elf`

**Relationships**

- Used by `FirmwareCrate`
- Supports `BringUpWorkflow`

**Validation Rules**

- MUST include the correct target-specific runner or equivalent documented flash
  command.
- MUST NOT include unrelated `rp_hsm` host tool aliases.
- MUST be documented in quickstart.

## Entity: FirmwareImage

**Fields**

- `source`: `FirmwareCrate`
- `build_mode`: release or documented default
- `target`: `riscv32imac-unknown-none-elf`
- `flash_method`: picotool runner or documented direct picotool command

**Relationships**

- Produced by `FirmwareCrate`
- Flashed during `BringUpWorkflow`

**Validation Rules**

- MUST be produced by the documented firmware build step.
- MUST be flashable using the documented picotool workflow.
- MUST boot and blink the board LED after flashing.

## Entity: BringUpWorkflow

**Fields**

- `prerequisites`: Rust target support, picotool, supported RP2350 board
- `host_build_step`: build cli crate on host
- `firmware_build_step`: build firmware for RP2350 target
- `flash_step`: flash with picotool
- `verify_step`: observe reset and LED blink
- `deferred_scope`: usb-cdc-console, cli-core, builtin-commands

**Relationships**

- Uses `Workspace`, `CargoConfig`, `CliCrate`, `FirmwareCrate`, and
  `FirmwareImage`

**Validation Rules**

- MUST be reproducible from a clean checkout.
- MUST not require prior knowledge of `rp_hsm`.
- MUST clearly separate host build, firmware build, flash, and verification
  failures.
- MUST document intentionally deferred CLI and USB work.
