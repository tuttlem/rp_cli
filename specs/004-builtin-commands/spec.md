# Feature Specification: Builtin Commands

**Feature Branch**: `004-builtin-commands`
**Created**: 2026-04-09
**Status**: Draft
**Input**: User description: "builtin-commands"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Discover Available Commands (Priority: P1)

As an operator connected to `rp_cli`, I want to run `help` and see the available
built-in commands with their purpose so that I can learn the command surface
without consulting source code or project history.

**Why this priority**: A usable shell must be self-describing. Without command
discovery, the command runtime is still difficult to operate.

**Independent Test**: Connect to the CLI, run `help`, and confirm it returns a
structured `ok` response listing the available built-in commands and their
purpose.

**Acceptance Scenarios**:

1. **Given** the CLI is ready for input, **When** the operator enters `help`,
   **Then** the system returns `ok` followed by the available built-in commands
   and their purpose.
2. **Given** the built-in command set is registered, **When** `help` runs,
   **Then** the output includes `help`, `sys`, and LED control commands.
3. **Given** the operator passes invalid arguments to `help`, **When** the
   command executes, **Then** the system returns an explicit `err: ...` response.

---

### User Story 2 - Inspect Basic System State (Priority: P2)

As an operator, I want a `sys` command that reports basic runtime and platform
status so that I can confirm the device is alive and inspect core system state.

**Why this priority**: Operators need at least one read-only introspection command
to verify the shell is attached to the expected runtime and that the device is
operating normally.

**Independent Test**: Run `sys` from the CLI and confirm it returns a structured
`ok` response containing the defined system status fields in a stable format.

**Acceptance Scenarios**:

1. **Given** the CLI is ready for input, **When** the operator enters `sys`,
   **Then** the system returns `ok` followed by the defined status output.
2. **Given** the operator runs `sys` repeatedly without state changes, **When**
   the command executes, **Then** the output remains deterministic.
3. **Given** the operator passes invalid arguments to `sys`, **When** the
   command executes, **Then** the system returns an explicit `err: ...` response.

---

### User Story 3 - Control and Observe the LED (Priority: P3)

As an operator, I want to control the board LED through commands and query its
state so that device state is both controllable and observable through the CLI.

**Why this priority**: LED control is the simplest end-to-end proof that the
command interface can change and report runtime state without hidden control
paths.

**Independent Test**: Run `led on`, `led off`, and `led status` from the CLI and
confirm the command responses are structured, the LED state changes when
requested, and `led status` reports the observable state accurately.

**Acceptance Scenarios**:

1. **Given** the LED is off, **When** the operator enters `led on`, **Then** the
   system returns `ok` and the LED state becomes on.
2. **Given** the LED is on, **When** the operator enters `led off`, **Then** the
   system returns `ok` and the LED state becomes off.
3. **Given** the operator enters `led status`, **When** the command executes,
   **Then** the system returns `ok` followed by the current LED state.
4. **Given** the operator enters an unsupported LED subcommand or invalid
   arguments, **When** the command executes, **Then** the system returns an
   explicit `err: ...` response.

### Edge Cases

- The operator enters an unknown command; the system must still return
  deterministic `err: ...` output.
- The operator enters valid command names with invalid arguments or subcommands;
  the system must return explicit `err: ...` responses.
- The operator repeats `help`, `sys`, or `led status` without changing state; the
  output must remain deterministic.
- The operator requests `led on` when the LED is already on or `led off` when it
  is already off; the command must respond predictably without corrupting state.
- Hardware-backed LED control fails or is temporarily unavailable; the failure
  must be surfaced as explicit command output without crashing the runtime.
- The built-in commands must not break the existing USB CDC console prompt,
  parser, registry, or firmware build and flash workflow.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST provide a built-in `help` command exposed through
  the CLI runtime.
- **FR-002**: The `help` command MUST return `ok` followed by the available
  built-in commands and their purpose.
- **FR-003**: The system MUST provide a built-in `sys` command exposed through the
  CLI runtime.
- **FR-004**: The `sys` command MUST return `ok` followed by a defined set of
  basic system status fields sufficient to identify and inspect the current
  runtime state.
- **FR-005**: The system MUST provide LED control through the CLI with at least
  `led on`, `led off`, and `led status`.
- **FR-006**: `led on` and `led off` MUST return `ok` for successful state
  transitions or idempotent requests and MUST NOT rely on hidden non-command
  control paths.
- **FR-007**: `led status` MUST return `ok` followed by the observable current LED
  state.
- **FR-008**: Each built-in command MUST define a name, help text, accepted
  arguments, success output, and error behavior consistent with the project
  constitution.
- **FR-009**: Invalid arguments, unsupported subcommands, and hardware failures
  MUST return explicit `err: <message>` output without crashing the runtime.
- **FR-010**: Built-in command registration and command behavior MUST remain
  deterministic and host-testable through the CLI core.
- **FR-011**: Hardware-specific LED access MUST stay behind firmware or platform
  service boundaries and MUST NOT leak RP2350, HAL, or USB dependencies into the
  host-buildable CLI crate.
- **FR-012**: The feature MUST preserve the existing CLI core loop, USB CDC
  console prompt behavior, and firmware build/flash workflow.

### Key Entities *(include if feature involves data)*

- **Builtin Command Definition**: A named built-in command with help text,
  accepted arguments, and success/error behavior.
- **System Status Surface**: The defined set of runtime fields returned by `sys`.
- **LED State Surface**: The observable LED state reported by `led status` and
  controlled by `led on` and `led off`.
- **Platform LED Service Boundary**: The firmware-owned or platform-owned surface
  that performs LED hardware interaction without leaking hardware dependencies
  into the CLI crate.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Running `help` returns `ok` and lists the available built-in
  commands in 100% of verified runs.
- **SC-002**: Running `sys` returns `ok` and the defined status fields in 100% of
  covered host and firmware verification runs.
- **SC-003**: Running `led on`, `led off`, and `led status` returns structured
  output and reflects the observable LED state in 100% of verified hardware runs.
- **SC-004**: Invalid built-in command arguments and unsupported LED subcommands
  return explicit `err: ...` output in 100% of covered cases.
- **SC-005**: The host-buildable CLI crate continues to build and test
  successfully without RP2350, HAL, or USB dependency leakage.
- **SC-006**: Firmware continues to build, flash, and present the `rp>` prompt
  with the built-in commands available over the existing USB CDC console.

## Assumptions

- The existing CLI core provides the parser, registry, dispatch, and structured
  result formatting used by the built-in commands.
- `help`, `sys`, and LED commands are the first operational built-ins; broader
  command families such as RNG, HSM, or DSP control remain future work.
- The LED command uses the board LED already proven during workspace bring-up.
- The `sys` command remains intentionally minimal in this feature and focuses on
  core runtime/system identity rather than a full diagnostics surface.
