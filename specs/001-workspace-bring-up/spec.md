# Feature Specification: Workspace Bring-Up

**Feature Branch**: `001-workspace-bring-up`
**Created**: 2026-04-08
**Status**: Draft
**Input**: User description: "Establish rp_cli as a multi-crate workspace with
firmware and cli crates, prove RP2350 platform bring-up with a minimal LED blink,
and document the build and picotool flash workflow."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Bring Up Firmware on Hardware (Priority: P1)

As a developer with a supported RP2350 board, I want to build, flash, and run a
minimal firmware image so that I can prove the embedded platform and hardware
workflow work before any CLI functionality is added.

**Why this priority**: Hardware bring-up is the operational foundation for every
future runtime feature. Without a reliable build, flash, and blink workflow, later
USB and CLI features cannot be validated on device.

**Independent Test**: From a clean checkout, follow the documented toolchain,
build, flash, and verify steps. The test passes when the device boots after
flashing and the LED blinks in a predictable visible pattern.

**Acceptance Scenarios**:

1. **Given** a clean checkout and required tools installed, **When** the developer
   follows the documented firmware build step, **Then** a firmware image is
   produced without requiring prior knowledge of the reference project.
2. **Given** a built firmware image and an RP2350 device in the expected flashing
   state, **When** the developer follows the documented flash step, **Then** the
   device boots and the LED begins blinking without additional manual recovery.
3. **Given** the blink firmware is running, **When** the developer observes the
   board LED, **Then** the blink pattern is visible and repeatable.

---

### User Story 2 - Use a Clean Workspace Structure (Priority: P2)

As a developer extending rp_cli, I want the repository organized as a multi-crate
workspace so that platform-independent command runtime work remains separate from
embedded firmware work.

**Why this priority**: Workspace separation prevents embedded dependencies and
hardware assumptions from leaking into the future command runtime.

**Independent Test**: Inspect the repository and build the platform-independent
crate on the host. The test passes when the workspace contains separate firmware
and cli crates and the cli crate builds without embedded platform dependencies.

**Acceptance Scenarios**:

1. **Given** a clean checkout, **When** the developer inspects the workspace,
   **Then** it declares exactly the intended firmware and cli crate members for
   this bring-up feature.
2. **Given** the workspace exists, **When** the developer builds the cli crate on
   the host, **Then** it succeeds without RP2350, HAL, or USB dependencies.

---

### User Story 3 - Reproduce the Workflow Without rp_hsm Context (Priority: P3)

As a new contributor, I want self-contained setup, build, flash, and verification
instructions so that I can reproduce platform bring-up without knowing the rp_hsm
reference project.

**Why this priority**: The reference project may guide implementation, but rp_cli
must stand on its own operational documentation.

**Independent Test**: A developer follows only the rp_cli documentation from a
clean checkout. The test passes when they can identify required tools, build the
host crate, build firmware, flash the device, and verify LED blinking.

**Acceptance Scenarios**:

1. **Given** a new contributor has no rp_hsm knowledge, **When** they read the
   bring-up documentation, **Then** they can identify the required toolchain and
   flashing tool.
2. **Given** the documented steps are followed in order, **When** the developer
   reaches verification, **Then** they can confirm success by observing the device
   reset and LED blink.

### Edge Cases

- The device is not connected, not in the expected flashing state, or not visible
  to the flashing tool; documentation must state how to recognize this failure.
- The required embedded target support or flashing tool is missing; documentation
  must list prerequisites clearly enough for a developer to correct the setup.
- The firmware build succeeds but flashing fails; the workflow must separate build
  success from flash success so the failing stage is obvious.
- The device flashes but does not blink; verification steps must make this a clear
  failure of platform bring-up.
- The cli crate accidentally gains embedded-only dependencies; host build
  verification must catch the regression.
- The firmware crate accidentally includes parser, dispatch, command trait, USB
  CDC, serial console, or command implementation work; scope review must reject it
  for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The repository MUST be organized as a workspace with separate
  firmware and cli crate members.
- **FR-002**: The cli crate MUST be a platform-independent library scaffold that
  builds successfully on the host.
- **FR-003**: The cli crate MUST NOT depend on RP2350-specific, HAL-specific, or
  USB-specific components.
- **FR-004**: The firmware crate MUST be an embedded runtime scaffold capable of
  building a minimal RP2350 firmware image.
- **FR-005**: The firmware crate MUST initialize the board sufficiently to toggle
  a board LED in a visible loop.
- **FR-006**: The firmware crate MUST NOT include CLI parser, command dispatch,
  command trait, USB CDC, serial console, or command implementation functionality.
- **FR-007**: The workspace MUST include target and flashing configuration needed
  for the documented firmware workflow.
- **FR-008**: The target and flashing configuration MUST be based only on the
  reference project's platform bring-up patterns needed for this feature.
- **FR-009**: The implementation MUST NOT import HSM logic, cryptographic
  abstractions, host tools, protocol code, or unrelated modules from the reference
  project.
- **FR-010**: Documentation MUST describe prerequisites, host build, firmware
  build, flash, and hardware verification steps.
- **FR-011**: Documentation MUST state what was intentionally deferred, including
  CLI parser, command dispatch, command trait, USB CDC, serial console, and command
  implementations.
- **FR-012**: The build and flash workflow MUST be reproducible from a clean
  checkout without requiring prior rp_hsm knowledge.

### Key Entities *(include if feature involves data)*

- **Workspace**: The top-level project organization that contains the firmware
  and cli crate members.
- **cli crate**: The future platform-agnostic command runtime boundary. In this
  feature it is only a minimal host-building library scaffold.
- **firmware crate**: The RP2350 embedded runtime boundary. In this feature it is
  only a minimal blink-capable firmware binary scaffold.
- **Bring-up workflow**: The documented sequence for installing prerequisites,
  building the host crate, building firmware, flashing the device, and verifying
  LED blink behavior.
- **Reference configuration**: The known-good platform bring-up settings adapted
  from rp_hsm while excluding unrelated HSM, cryptographic, and protocol logic.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A developer can complete all documented clean-checkout bring-up
  steps through LED blink verification without consulting rp_hsm.
- **SC-002**: The host-only cli crate build succeeds from a clean checkout.
- **SC-003**: The firmware build produces a flashable firmware image for the
  target board from a clean checkout.
- **SC-004**: The documented flashing step completes successfully and causes the
  device to boot the new firmware.
- **SC-005**: The board LED blinks in a visible, repeatable pattern after flashing.
- **SC-006**: Review confirms zero CLI parser, command dispatch, command trait,
  USB CDC, serial console, or command implementation code was introduced.
- **SC-007**: Review confirms no unrelated HSM, cryptographic, protocol, or host
  tooling code was copied from the reference project.
- **SC-008**: A contributor can identify the intentionally deferred follow-up
  specs from the documentation: usb-cdc-console, cli-core, and builtin-commands.

## Assumptions

- The target board is an RP2350 board with an LED that can be controlled by the
  minimal firmware bring-up code.
- The reference project is available locally or otherwise accessible during
  planning and implementation so only the required platform bring-up configuration
  can be adapted.
- The initial workspace members for this feature are limited to firmware and cli.
- The firmware workflow uses the proven target and flashing approach supplied in
  the feature request unless planning identifies a required board-specific
  adjustment.
- The flash verification expects a connected board and permits normal bootloader
  or flashing-mode preparation before running the documented flash command.
