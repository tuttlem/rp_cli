# Feature Specification: USB CDC Console

**Feature Branch**: `002-usb-cdc-console`
**Created**: 2026-04-08
**Status**: Draft
**Input**: User description: "usb-cdc-console"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Open an Interactive USB Console (Priority: P1)

As a developer connected to the RP2350 over USB, I want the device to enumerate as
a USB CDC serial console and present an interactive prompt so that I can begin
using rp_cli through a standard host serial terminal.

**Why this priority**: Without a working USB console transport, there is no usable
interactive interface for the command runtime on the target device.

**Independent Test**: Flash the firmware, connect the board to a host, open the USB
CDC serial device with a standard terminal, and confirm the console shows the
`rp>` prompt and accepts line-oriented input without crashing or hanging.

**Acceptance Scenarios**:

1. **Given** firmware with USB console support is running on the RP2350,
   **When** the board is connected to a host over USB, **Then** the host detects a
   USB CDC serial interface for the device.
2. **Given** the host opens the USB CDC console, **When** the session becomes
   active, **Then** the operator is shown the `rp>` prompt.
3. **Given** the operator types a full line into the console, **When** the device
   receives that line, **Then** the line is delivered into the console input path
   in order and the session remains responsive.

---

### User Story 2 - Keep Console Sessions Predictable (Priority: P2)

As a developer using the USB console, I want connection, disconnection, and idle
behavior to be predictable so that the device remains usable during repeated test
cycles.

**Why this priority**: USB serial consoles are only practical when reconnects and
host terminal churn do not force reflashing or leave the console in a broken state.

**Independent Test**: Open the USB CDC terminal, disconnect and reconnect the host
session, and verify the device resumes a usable console session with the expected
prompt behavior and no crash or corrupted output state.

**Acceptance Scenarios**:

1. **Given** an active USB CDC console session, **When** the host terminal closes
   or disconnects, **Then** the device continues running without panic or reset.
2. **Given** the host reconnects to the device after a disconnect, **When** a new
   session is opened, **Then** the console returns to a usable `rp>` prompt state.
3. **Given** the console is idle, **When** no input is sent for an extended
   period, **Then** the device remains responsive and ready for the next line of
   input.

---

### User Story 3 - Verify the Console Without Extra Project Knowledge (Priority: P3)

As a new contributor, I want documented steps for building, flashing, connecting
to, and verifying the USB CDC console so that I can reproduce the feature without
learning project internals first.

**Why this priority**: The console feature becomes much easier to adopt and debug
when contributors can validate it from a clean checkout with standard host tools.

**Independent Test**: Follow only the rp_cli documentation from a clean checkout,
build and flash the firmware, connect to the USB CDC serial device with a host
terminal, and verify prompt and line-input behavior.

**Acceptance Scenarios**:

1. **Given** a clean checkout and required host tools, **When** the contributor
   follows the documented USB console workflow, **Then** they can connect to the
   device and observe the `rp>` prompt.
2. **Given** the contributor has connected to the device, **When** they type input
   and reconnect the session, **Then** they can verify prompt recovery and basic
   line-oriented console behavior from the documentation alone.

### Edge Cases

- The host sees the board over USB power but no CDC serial device appears; the
  feature must make this a detectable failure state.
- The host opens the serial device before the firmware is fully ready; the console
  must settle into a usable prompt state without requiring a reflash.
- The host sends partial lines, repeated line endings, or rapid sequential lines;
  the console must preserve line ordering and avoid corrupted session state.
- The host disconnects or resets the serial terminal while the firmware is
  running; the device must continue running and recover on reconnect.
- The console receives input before command parsing is fully implemented; the
  device must respond predictably without implying unsupported built-in command
  functionality.
- USB CDC support must not break the existing firmware build, flash, or board
  stability established by the workspace bring-up feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST expose an interactive console session over USB CDC on
  the RP2350 firmware.
- **FR-002**: When a host opens the USB CDC console, the system MUST present the
  `rp>` prompt.
- **FR-003**: The console MUST accept line-oriented input from the host and pass it
  into the console input path in the same order it was received.
- **FR-004**: The console MUST produce output over the USB CDC session using the
  existing rp_cli operational format constraints.
- **FR-005**: The device MUST remain running when the host connects, disconnects,
  or reconnects the USB CDC terminal.
- **FR-006**: Reconnecting to the console MUST return the operator to a usable
  prompt state without requiring reflashing.
- **FR-007**: USB CDC transport behavior MUST remain isolated from parser,
  registry, command execution, and platform-independent CLI core logic.
- **FR-008**: The system MUST keep hardware-specific USB handling inside firmware
  boundaries and MUST NOT introduce RP2350, HAL, or USB dependencies into the
  host-buildable `cli` crate.
- **FR-009**: The feature MUST preserve the deterministic command-loop contract by
  keeping console input and output line-oriented and predictable.
- **FR-010**: If full command functionality is not yet available, the console MUST
  respond predictably rather than implying unsupported built-in command behavior.
- **FR-011**: The build, flash, host connection, and verification workflow for the
  USB CDC console MUST be documented for a clean checkout.
- **FR-012**: The feature MUST preserve the successful firmware bring-up workflow
  and MUST NOT regress LED blink, firmware build, or flash reliability.

### Key Entities *(include if feature involves data)*

- **USB CDC Console Session**: The active interactive connection between the host
  serial terminal and the device.
- **Console Input Line**: A complete line of text received from the host and
  delivered into the console path.
- **Console Output Stream**: Prompt and response text sent from the device to the
  host over USB CDC.
- **Session State**: The observable connection lifecycle of the USB console,
  including disconnected, connected, and ready-for-input states.
- **Firmware USB Transport Boundary**: The firmware-owned layer that handles USB
  CDC transport without pulling hardware dependencies into the `cli` crate.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A host can detect and open the device as a USB CDC serial console
  after flashing the firmware.
- **SC-002**: In 100% of verified connection attempts, opening the console leads to
  a visible `rp>` prompt without reflashing.
- **SC-003**: In 100% of verified reconnect attempts, the device remains running
  and the console returns to a usable prompt state.
- **SC-004**: Contributors can complete the documented build, flash, connect, and
  verification workflow from a clean checkout without consulting prior project
  history.
- **SC-005**: The host-buildable `cli` crate continues to build successfully with
  no RP2350, HAL, or USB dependency leakage.
- **SC-006**: The firmware continues to build and flash successfully for the RP2350
  target with USB CDC console support enabled.
- **SC-007**: Review confirms the feature adds USB console transport only and does
  not silently introduce full built-in command functionality that belongs to later
  specs.

## Assumptions

- The existing RP2350 firmware bring-up and blink workflow remains the base for
  adding USB CDC console support.
- Contributors will use a standard host serial terminal to connect to the USB CDC
  device.
- This feature establishes transport and console session behavior, while richer
  command parsing and built-in command behavior remain the responsibility of later
  specs such as `cli-core` and `builtin-commands`.
- A single active host console session is sufficient for the initial USB CDC
  console feature.
