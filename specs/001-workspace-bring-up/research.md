# Research: Workspace Bring-Up

## Decision: Use a two-member Cargo workspace

Use a top-level workspace with members `crates/firmware` and `crates/cli` and
workspace package metadata for Rust 2024.

**Rationale**: The feature requires a clean separation between RP2350 firmware and
the platform-agnostic command runtime boundary. The local `rp_hsm` reference also
uses a workspace root with shared edition/version configuration, but rp_cli only
needs the two requested members.

**Alternatives considered**:

- Keep the current single root package: rejected because it cannot enforce the
  firmware/cli dependency boundary.
- Copy the full `rp_hsm` workspace shape: rejected because `host_tools` and
  protocol/HSM crates are unrelated to this bring-up feature.

## Decision: Target RP2350 RISC-V with `riscv32imac-unknown-none-elf`

Use the RISC-V target triple from the supplied config and local `rp_hsm`
reference.

**Rationale**: The reference workflow builds firmware with
`cargo build -p firmware --target riscv32imac-unknown-none-elf` and uses matching
RISC-V linker script configuration. Reusing this target minimizes experimentation
for first platform bring-up.

**Alternatives considered**:

- Use an Arm Cortex-M target: rejected because the requested known-good workflow
  and reference configuration target the RP2350 RISC-V core.
- Defer target selection: rejected because firmware build and flash validation
  require a concrete target.

## Decision: Adapt only the firmware build/flash aliases from `.cargo/config.toml`

Include `firmware-build` and `firmware-run` aliases and the target runner
configuration:

```toml
[alias]
firmware-build = "build -p firmware --target riscv32imac-unknown-none-elf"
firmware-run = "run -p firmware --target riscv32imac-unknown-none-elf"

[target.riscv32imac-unknown-none-elf]
rustflags = [
    "-C", "link-arg=--nmagic",
    "-C", "link-arg=-Trp235x_riscv.x",
    "-C", "link-arg=-Tdefmt.x",
]
runner = "picotool load -u -v -x -t elf"
```

**Rationale**: These are directly relevant to building and flashing the firmware
crate. The `probe`, `rphsmtool`, and developer-mode aliases from the reference
project are unrelated and would violate the scope constraints.

**Alternatives considered**:

- Copy the entire reference `.cargo/config.toml`: rejected because it would import
  host-tool and HSM-specific aliases.
- Use manual `picotool load target/...` only: rejected because the known-good
  runner path is simpler and more reproducible while documentation can still
  describe what it does.

## Decision: Use `rp235x-hal` with minimal embedded dependencies

Plan firmware dependencies around `rp235x-hal`, `embedded-hal`, `panic-halt`, and
`rp-binary-info`. Avoid `usb-device`, `usbd-serial`, protocol crates, crypto
crates, and HSM abstractions.

**Rationale**: The reference firmware uses `rp235x-hal` for RP2350 bring-up.
Blink only needs HAL-level board/GPIO/timer support plus minimal panic behavior
and optional binary metadata. USB, protocol, crypto, and host tooling are excluded
by the spec.

**Alternatives considered**:

- Use Embassy for the first blink: rejected for this plan because the local
  known-good RISC-V reference uses direct `rp235x-hal`, and the feature asks to
  prefer proven configuration over experimentation.
- Include USB-related dependencies early: rejected because USB CDC and serial
  console are explicitly deferred.

## Decision: Emit linker scripts from the firmware build script

Use a firmware `build.rs` to make `memory.x` and `rp235x_riscv.x` available to the
linker, mirroring the relevant reference-project pattern.

**Rationale**: The target rustflags refer to `rp235x_riscv.x`, and the reference
build script emits that file into the linker search path. This is directly needed
for reliable firmware linking.

**Alternatives considered**:

- Rely on linker scripts being discoverable from the crate root: rejected because
  the known-good reference explicitly emits scripts via `OUT_DIR`.
- Import all reference build-script comments and Arm support as-is: rejected
  unless required during implementation; the feature only needs RISC-V bring-up.

## Decision: Keep `cli` empty/minimal and host-only

Create `crates/cli` as a library scaffold with no embedded dependencies and no
parser, command trait, or dispatch code.

**Rationale**: The workspace boundary needs to exist now, but CLI behavior is
explicitly reserved for future `cli-core` and related specs.

**Alternatives considered**:

- Add placeholder parser or command traits: rejected as premature CLI code and
  explicitly outside scope.
- Delay creating the cli crate: rejected because the workspace architecture itself
  is part of the feature.

## Decision: Treat contracts as a developer workflow contract

Document the build/flash/verify sequence as a contract rather than API schemas or
command grammars.

**Rationale**: This feature has no runtime CLI contract, network API, or parser
grammar. The user-facing interface for this feature is the repeatable developer
workflow.

**Alternatives considered**:

- Create CLI command contracts: rejected because no CLI commands are implemented.
- Skip contracts entirely: rejected because the build/flash workflow is an
  external developer-facing interface and can be validated contractually.
