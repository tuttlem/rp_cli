# Research: Builtin Commands

## Decision: Replace the current autonomous blink loop with command-owned LED state

The firmware should stop toggling the LED on a timer and instead maintain an
explicit LED state that changes only through `led on` and `led off`.

**Rationale**: The constitution requires state to be observable and controlled
through commands. Leaving the background blink loop in place would create a
hidden control path and make `led status` unreliable or misleading.

**Alternatives considered**:

- Keep the blink loop and let `led status` report the most recent sampled state:
  rejected because the LED would still change independently of commands.
- Add a separate `blink` mode in this feature: rejected because it expands scope
  beyond the minimal builtin command set.

## Decision: Keep builtin command definitions in `crates/cli` and pass hardware access through command context

The `help`, `sys`, and `led` command definitions should live in `crates/cli`,
but execute against an explicit command context that firmware constructs with
system-status data and LED control callbacks or service methods.

**Rationale**: This preserves the architecture boundary established in the CLI
core: parsing, registry, dispatch, and command behavior remain host-testable,
while RP2350/HAL specifics stay in firmware.

**Alternatives considered**:

- Implement LED and `sys` commands directly in firmware: rejected because command
  behavior would diverge between host tests and hardware.
- Leak HAL types into `crates/cli`: rejected because it would break host builds
  and violate the constitution’s layer separation.

## Decision: Keep `sys` intentionally minimal and deterministic

The `sys` command should report a small fixed set of fields that identify the
runtime and expose immediately useful state, such as command runtime identity,
transport, and current LED state.

**Rationale**: The spec calls for basic runtime and platform status, not a full
diagnostics subsystem. A small fixed schema is easier to test, easier to read at
the prompt, and less likely to drift as transports and hardware features grow.

**Alternatives considered**:

- Include clocks, timers, or dynamic counters now: rejected because they either
  add hardware coupling or make deterministic host testing harder.
- Return only a generic “alive” message: rejected because it does not provide
  enough observable state to justify a separate `sys` command.

## Decision: Treat `help` as the authoritative listing of registered builtin commands

`help` should enumerate the active builtin command definitions and their purpose
from the same registry used for dispatch, rather than maintaining a separate
handwritten help table.

**Rationale**: The command registry already holds the metadata required by the
constitution. Reusing it keeps help output accurate as the builtin surface
changes and avoids duplicated documentation inside the runtime.

**Alternatives considered**:

- Hardcode a separate `help` listing: rejected because it would drift from the
  registered command set.
- Add command-specific sub-help now: rejected because argument discovery beyond
  the top-level list is outside this feature’s scope.

## Decision: Keep invalid builtin usage explicit and narrow

Invalid arguments, unsupported LED subcommands, and hardware failures should map
to explicit `err: <message>` responses with stable wording, while successful
commands keep a small, predictable output body.

**Rationale**: The shell is meant to feel operational and deterministic. Stable
error messages make host tests, hardware checks, and future scripting easier.

**Alternatives considered**:

- Accept extra arguments leniently: rejected because silent tolerance hides
  operator mistakes.
- Return transport-specific or debug-heavy hardware errors: rejected because the
  command surface should stay concise and human-first.
