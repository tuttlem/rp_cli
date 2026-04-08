# Research: USB CDC Console

## Decision: Use `usb-device` plus `usbd-serial` in `firmware` only

Add `usb-device` and `usbd-serial` to `crates/firmware` and keep all USB CDC
setup inside the firmware crate.

**Rationale**: The local `rp_hsm` reference already proves this stack on the same
RP2350 target and HAL. Reusing the same transport layer minimizes bring-up risk
while preserving the workspace boundary that keeps `cli` host-buildable and free
of RP2350, HAL, and USB dependencies.

**Alternatives considered**:

- Introduce USB abstractions in `cli`: rejected because it violates the required
  firmware/host boundary.
- Use a different USB serial stack: rejected because the current project already
  has a known-good local reference for `usb-device` and `usbd-serial`.

## Decision: Model USB console readiness around the CDC session state and DTR

Treat USB enumeration and terminal attachment as separate phases. Poll the USB
device continuously, but consider the console session ready only after the host
opens the CDC terminal and asserts DTR.

**Rationale**: The `rp_hsm` reference uses `serial.dtr()` to distinguish a live
host terminal session from mere device enumeration. That aligns with the spec's
need for predictable reconnect behavior and avoids emitting prompt/output before a
host terminal is actually attached.

**Alternatives considered**:

- Print the prompt immediately after enumeration: rejected because it can race the
  host terminal open and produce inconsistent first-session behavior.
- Ignore DTR entirely: rejected because reconnect handling becomes less
  predictable.

## Decision: Keep console behavior line-oriented with a fixed-capacity buffer

Accumulate incoming bytes into a bounded line buffer and only hand off complete
lines terminated by `\\r`, `\\n`, or `\\r\\n`.

**Rationale**: The constitution requires a deterministic input path. A fixed-size
line buffer with explicit end-of-line handling preserves input order, bounds
memory use, and gives a clear place to define behavior for partial lines and
repeated line endings.

**Alternatives considered**:

- Process bytes immediately as commands: rejected because parser and dispatch are
  deferred to later specs.
- Use dynamically allocated strings: rejected because the firmware should prefer
  static memory and minimal allocation pressure.

## Decision: Return a deterministic placeholder response for received lines

Until `cli-core` and built-in commands exist, the firmware console should respond
to a complete input line with an explicit, stable placeholder such as
`err: command runtime not available` and then restore the `rp>` prompt.

**Rationale**: The feature spec explicitly forbids implying unsupported built-in
command behavior. A single placeholder response is honest, deterministic, and
compatible with the constitution's structured output requirements.

**Alternatives considered**:

- Echo the line only: rejected because it does not communicate the absence of
  command execution capability.
- Silently drop complete lines: rejected because it makes the console appear
  broken.
- Implement `help` or other built-ins early: rejected because command behavior is
  reserved for later specs.

## Decision: Separate USB transport/session logic from firmware bring-up

Keep clock, timer, GPIO, and USB peripheral initialization in `main.rs`, but move
CDC session management, prompt emission, buffering, and line handling into a
dedicated firmware module.

**Rationale**: This preserves a clear boundary between board bring-up and console
runtime behavior. It also creates a narrow transport/session surface that later
parser integration can consume without entangling low-level USB setup with command
logic.

**Alternatives considered**:

- Leave everything in `main.rs`: rejected because reconnect handling, prompt
  management, and line buffering will quickly obscure board bring-up logic.
- Push session logic into `cli`: rejected because it would leak embedded transport
  details into the platform-agnostic crate.

## Decision: Preserve the existing build/flash workflow and add terminal-based verification

Continue using `cargo firmware-build`, `cargo firmware-run`, and the
`picotool load -u -v -x -t elf` runner, then verify the feature with a standard
host serial terminal connected to the enumerated CDC device.

**Rationale**: The workspace bring-up feature already established a working flash
path. This feature should add only the minimum additional host steps needed to
observe enumeration, prompt display, line input handling, and reconnect recovery.

**Alternatives considered**:

- Change the flashing workflow while adding USB CDC: rejected because it mixes two
  unrelated variables and increases bring-up risk.
- Rely on a custom host utility for verification: rejected because the spec
  requires a clean-checkout workflow using standard tools and no prior project
  knowledge.
