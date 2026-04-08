# Feature Specification: CLI Core

**Feature Branch**: `003-cli-core`
**Created**: 2026-04-09
**Status**: Draft
**Input**: User description: "cli-core"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Run the Core Command Loop (Priority: P1)

As a developer using `rp_cli`, I want a complete line of console input to be
parsed, dispatched, executed, and returned as structured output so that the
prompt is backed by a real command runtime instead of a transport-only placeholder.

**Why this priority**: This is the minimum slice that turns the project from a
USB prompt into an actual command runtime.

**Independent Test**: Run the command loop against a host test harness with
registered test commands and confirm that complete input lines produce the
expected `ok` or `err: ...` output in deterministic order.

**Acceptance Scenarios**:

1. **Given** a complete input line for a registered command, **When** the line is
   processed by the CLI core, **Then** the system parses the command, dispatches
   it, executes it, and returns structured success output.
2. **Given** a complete input line for an unknown command, **When** the line is
   processed by the CLI core, **Then** the system returns an explicit
   `err: ...` response without crashing or hanging.
3. **Given** a command runtime with registered commands, **When** multiple lines
   are processed in sequence, **Then** results are returned in the same order the
   lines were received.

---

### User Story 2 - Keep Command Behavior Deterministic and Observable (Priority: P2)

As a developer building on `rp_cli`, I want command parsing, argument handling,
and result formatting to be consistent and observable so that command behavior is
predictable across transports and host tests.

**Why this priority**: Deterministic and explicit behavior is central to the
project constitution and must be established before more commands are added.

**Independent Test**: Exercise the CLI core in host tests with valid input,
unknown commands, malformed arguments, repeated whitespace, and repeated
invocations, then confirm identical input and runtime state produce identical
results.

**Acceptance Scenarios**:

1. **Given** an input line with leading, trailing, or repeated internal
   whitespace, **When** the CLI core parses the line, **Then** it applies a
   predictable normalization rule and preserves argument order.
2. **Given** a command returns success, **When** the CLI core formats the result,
   **Then** the response begins with `ok` and includes any additional output in a
   consistent way.
3. **Given** a command fails due to parse, lookup, or execution error, **When**
   the CLI core formats the result, **Then** the response begins with
   `err: ` followed by an explicit message.

---

### User Story 3 - Integrate the Core Without Hardware Leakage (Priority: P3)

As a contributor, I want the CLI core to remain host-buildable and transport
agnostic while still being callable from firmware so that future USB, UART, and
host harness transports can all use the same runtime behavior.

**Why this priority**: The command runtime will become hard to test and evolve if
   parser and dispatch logic are mixed with RP2350 or USB-specific code.

**Independent Test**: Build the CLI core on the host, connect the firmware
console to it through an integration boundary, and confirm the same core behavior
is available without introducing hardware dependencies into the host CLI crate.

**Acceptance Scenarios**:

1. **Given** the CLI core is compiled on a host machine, **When** it is built
   without RP2350 hardware support, **Then** it succeeds with no hardware-specific
   dependency leakage.
2. **Given** firmware receives a complete console line, **When** it forwards the
   line to the CLI core, **Then** the response returned to the console matches the
   host-tested command runtime behavior.
3. **Given** future transports need to call the CLI core, **When** they integrate
   with the runtime, **Then** they do so through the same line-in/result-out
   interface rather than transport-specific command logic.

### Edge Cases

- Input is empty or contains only whitespace; the runtime must respond
  predictably and return control to the prompt.
- A command name is not registered; the runtime must return `err: ...` without
  implying a command exists.
- Arguments are missing, malformed, or too numerous for the target command; the
  runtime must return an explicit `err: ...` result.
- Multiple spaces or mixed spacing appear between command tokens; parsing rules
  must remain deterministic.
- A command produces additional success output lines; formatting must still begin
  with `ok`.
- Firmware transport is unavailable or not part of the current test path; the
  host-testable CLI core must still operate independently.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST implement the core loop `input -> parser -> command
  dispatch -> execution -> output` for complete console input lines.
- **FR-002**: The system MUST parse a complete input line into a command name and
  ordered arguments using deterministic rules.
- **FR-003**: The system MUST support registration of named commands together with
  their help text, accepted arguments, and executable behavior.
- **FR-004**: The system MUST dispatch registered command names to the matching
  command implementation and return the command result.
- **FR-005**: The system MUST return `ok` for successful command execution and
  `err: <message>` for parse, lookup, validation, or execution failures.
- **FR-006**: The system MUST provide a deterministic response for empty input,
  unknown commands, and invalid arguments.
- **FR-007**: The system MUST preserve input ordering so lines are processed and
  answered in the same order they are received.
- **FR-008**: The system MUST make command metadata available to support future
  discoverability and help output even if richer built-in help behavior is added
  in a later feature.
- **FR-009**: The CLI core MUST build and run in host tests without RP2350, HAL,
  or USB dependencies.
- **FR-010**: The firmware MUST be able to pass complete lines into the CLI core
  and emit the returned structured output without reimplementing parser or
  dispatch behavior in transport code.
- **FR-011**: The feature MUST preserve transport-agnostic boundaries so the same
  CLI core can be called from USB CDC, UART, or a host test harness.
- **FR-012**: The feature MUST NOT silently introduce the project’s full set of
  built-in commands; it establishes the runtime core and only the minimum command
  surface needed to validate that core.
- **FR-013**: The system MUST provide host-testable coverage for parser behavior,
  command registration, command dispatch, success formatting, and error
  formatting.

### Key Entities *(include if feature involves data)*

- **Parsed Command Line**: A complete input line broken into a command name and
  ordered argument tokens.
- **Command Definition**: The metadata and executable behavior for a named
  command, including help text, accepted arguments, and result rules.
- **Command Registry**: The lookup surface that owns registered command
  definitions and resolves command names for dispatch.
- **Command Result**: The structured success or error output returned by command
  execution.
- **CLI Runtime Interface**: The transport-agnostic boundary that accepts a
  complete line and returns formatted output.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Host tests verify that registered commands, unknown commands, empty
  input, and invalid arguments all return deterministic results in 100% of covered
  cases.
- **SC-002**: The CLI core builds successfully on host systems without RP2350,
  HAL, or USB dependency leakage.
- **SC-003**: For a representative set of repeated test inputs, identical input
  and runtime state produce identical output in 100% of covered cases.
- **SC-004**: When integrated with the firmware console, a complete input line is
  answered with structured CLI core output rather than the transport-only
  placeholder response.
- **SC-005**: Contributors can identify the parser, registry, dispatch, and
  result-formatting boundaries from project documentation and tests without
  consulting prior project history.
- **SC-006**: Review confirms the feature adds the command runtime core only and
  does not silently absorb the broader built-in command roadmap.

## Assumptions

- The existing USB CDC console remains the active transport used to exercise the
  CLI core on hardware, but the core itself stays transport-agnostic.
- This feature establishes parser, registry, dispatch, and result formatting in
  the host-buildable CLI crate, while broader built-in command coverage remains
  the responsibility of later features such as `builtin-commands`.
- A minimal command surface may be introduced only as needed to validate the core
  runtime behavior, not to satisfy the full operational command set.
- Runtime state required for parsing and dispatch is RAM-only unless a later
  feature explicitly adds persistence.
