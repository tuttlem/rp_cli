# Tasks: USB CDC Console

**Input**: Design documents from `/specs/002-usb-cdc-console/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/usb-cdc-console-workflow.md, quickstart.md

**Tests**: The feature requires build validation, flash validation, and hardware
USB CDC verification. No parser, registry, or command-execution host tests are
generated because those layers remain explicitly deferred.

**Organization**: Tasks are grouped by user story so USB transport bring-up,
reconnect behavior, and contributor documentation can be implemented and verified
incrementally.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel with other `[P]` tasks in the same phase when files do not overlap
- **[Story]**: User story label for story phases only
- Every task includes an exact file path or command target path

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Prepare the firmware crate for USB CDC work without changing the host `cli` boundary.

- [X] T001 Add `usb-device` and `usbd-serial` firmware dependencies in `crates/firmware/Cargo.toml`
- [X] T002 [P] Create the USB console module skeleton in `crates/firmware/src/usb_console.rs`
- [X] T003 [P] Update the bring-up overview and deferred-scope notes for the new feature in `README.md`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Establish the transport/session boundary and fixed-capacity console state that all stories rely on.

**CRITICAL**: No user story work can begin until this phase is complete.

- [X] T004 Define session state, fixed-capacity line buffering, and placeholder response helpers in `crates/firmware/src/usb_console.rs`
- [X] T005 Define firmware-local USB CDC transport setup and polling interfaces in `crates/firmware/src/usb_console.rs`
- [X] T006 Wire `crates/firmware/src/main.rs` to initialize the USB peripheral, own the console transport module, and preserve the existing LED blink loop
- [X] T007 Run `cargo build -p cli` and verify `crates/cli/Cargo.toml` and `crates/cli/src/lib.rs` remain free of RP2350, HAL, and USB dependencies

**Checkpoint**: Firmware owns a clean USB console boundary, and the host `cli` crate boundary is still intact.

---

## Phase 3: User Story 1 - Open an Interactive USB Console (Priority: P1) MVP

**Goal**: Enumerate as a USB CDC serial device, show the `rp>` prompt, and accept complete input lines predictably.

**Independent Test**: Flash the firmware, connect the board to a host, open the USB CDC serial device with a standard terminal, and confirm the console shows `rp>` and accepts complete lines without hanging.

### Implementation for User Story 1

- [X] T008 [US1] Implement USB CDC device creation, descriptors, and enumeration support in `crates/firmware/src/usb_console.rs`
- [X] T009 [US1] Implement prompt emission and ready-for-input activation on host session open in `crates/firmware/src/usb_console.rs`
- [X] T010 [US1] Implement ordered line accumulation and line-ending handling for `\r`, `\n`, and `\r\n` in `crates/firmware/src/usb_console.rs`
- [X] T011 [US1] Implement deterministic placeholder output and prompt reissue for complete input lines in `crates/firmware/src/usb_console.rs`
- [X] T012 [US1] Integrate the USB console polling loop into `crates/firmware/src/main.rs` without regressing the existing board boot path
- [X] T013 [US1] Run `cargo firmware-build` and fix firmware compile or linker issues in `crates/firmware/Cargo.toml`, `crates/firmware/src/main.rs`, and `crates/firmware/src/usb_console.rs`
- [X] T014 [US1] Flash with `cargo firmware-run` and verify USB CDC enumeration, `rp>` prompt, and placeholder line-response behavior on RP2350 hardware

**Checkpoint**: The board enumerates as a USB CDC console, opens to `rp>`, and handles complete lines predictably.

---

## Phase 4: User Story 2 - Keep Console Sessions Predictable (Priority: P2)

**Goal**: Make disconnect, reconnect, and idle behavior stable so repeated terminal sessions do not require reflashing.

**Independent Test**: Open the USB CDC terminal, close it, reconnect it, and verify the device stays running and returns to a usable `rp>` prompt state without corrupted output.

### Implementation for User Story 2

- [X] T015 [US2] Implement DTR-aware session transitions for disconnected, connected, and ready states in `crates/firmware/src/usb_console.rs`
- [X] T016 [US2] Implement reconnect-safe prompt reset and stale-input cleanup on session loss in `crates/firmware/src/usb_console.rs`
- [X] T017 [US2] Implement idle-safe polling so `crates/firmware/src/main.rs` and `crates/firmware/src/usb_console.rs` remain responsive without host input
- [X] T018 [US2] Handle partial-line overflow and repeated line-ending edge cases explicitly in `crates/firmware/src/usb_console.rs`
- [X] T019 [US2] Flash with `cargo firmware-run` and verify disconnect, reconnect, and idle-session behavior on RP2350 hardware

**Checkpoint**: Closing and reopening the terminal no longer disrupts the running firmware or the console prompt state.

---

## Phase 5: User Story 3 - Verify the Console Without Extra Project Knowledge (Priority: P3)

**Goal**: Document a clean-checkout workflow for building, flashing, connecting to, and verifying the USB CDC console.

**Independent Test**: Follow only rp_cli documentation from a clean checkout to build the firmware, flash the board, open the host serial terminal, and verify prompt, line input, and reconnect behavior.

### Implementation for User Story 3

- [X] T020 [US3] Document USB CDC prerequisites, host terminal options, and board assumptions in `README.md`
- [X] T021 [US3] Document firmware build, flash, device-detection, and terminal-connect steps from `specs/002-usb-cdc-console/quickstart.md` in `README.md`
- [X] T022 [US3] Document prompt verification, placeholder line-response expectations, reconnect checks, and failure cases in `README.md`
- [X] T023 [US3] Document intentionally deferred `cli-core`, `builtin-commands`, parser, registry, and real command execution scope in `README.md`

**Checkpoint**: A contributor can verify the USB CDC console using only rp_cli documentation.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final validation across firmware behavior, workspace boundaries, and docs.

- [X] T024 Run `cargo fmt` for `crates/firmware/src/main.rs` and `crates/firmware/src/usb_console.rs`
- [X] T025 Run `cargo build -p cli` and `cargo firmware-build` to validate workspace and firmware build integrity after the USB CDC changes
- [X] T026 Review `crates/firmware/Cargo.toml`, `crates/cli/Cargo.toml`, and `crates/cli/src/lib.rs` to confirm no parser, registry, command execution, or non-firmware USB dependencies were introduced
- [X] T027 Validate `README.md` against `specs/002-usb-cdc-console/contracts/usb-cdc-console-workflow.md` and `specs/002-usb-cdc-console/quickstart.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 Setup**: No dependencies.
- **Phase 2 Foundational**: Depends on Phase 1 completion; blocks all user stories.
- **Phase 3 US1**: Depends on Phase 2; delivers the MVP USB CDC console.
- **Phase 4 US2**: Depends on Phase 2 and builds on the US1 console transport implementation.
- **Phase 5 US3**: Depends on the validated workflow from US1 and reconnect behavior from US2.
- **Phase 6 Polish**: Depends on all selected user stories being complete.

### User Story Dependencies

- **US1 Open an Interactive USB Console**: Depends on the Phase 2 transport boundary and fixed-capacity console state.
- **US2 Keep Console Sessions Predictable**: Depends on the working US1 console transport because reconnect behavior extends the same session lifecycle.
- **US3 Verify the Console Without Extra Project Knowledge**: Depends on the final commands and observed behavior from US1 and US2 so the documentation matches reality.

### Within Each User Story

- **US1**: Create the USB CDC device, emit the prompt, accept complete lines, return the placeholder response, then build and flash-verify on hardware.
- **US2**: Add lifecycle transitions, reconnect cleanup, idle behavior, and line-edge-case handling, then hardware-verify repeated sessions.
- **US3**: Document prerequisites first, then build/flash/connect steps, then verification expectations and deferred scope.

---

## Parallel Opportunities

- T002 and T003 can run in parallel after T001 because they touch different files.
- Within the setup already created by US1, reconnect logic tasks can be split across T016 and T018 only if carefully coordinated in `crates/firmware/src/usb_console.rs`; otherwise keep them sequential.
- Documentation drafting for US3 can be prepared from the plan artifacts, but T021 through T023 should be finalized after hardware behavior is verified.

## Parallel Example: User Story 3

```bash
Task: "T020 [US3] Document USB CDC prerequisites, host terminal options, and board assumptions in README.md"
Task: "T021 [US3] Document firmware build, flash, device-detection, and terminal-connect steps from specs/002-usb-cdc-console/quickstart.md in README.md"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 Setup.
2. Complete Phase 2 Foundational tasks.
3. Complete Phase 3 User Story 1.
4. Stop and validate `cargo firmware-build`, `cargo firmware-run`, USB CDC enumeration, prompt display, and placeholder line response on hardware.

### Incremental Delivery

1. Complete Setup and Foundational phases.
2. Deliver US1 USB CDC enumeration, prompt, and line-input behavior.
3. Deliver US2 reconnect and idle-session stability.
4. Deliver US3 self-contained contributor documentation.
5. Run Phase 6 final validation.

### Scope Guardrails

- Do not implement parser, command registry, command dispatch, or real built-in commands in this feature.
- Do not move USB transport concerns into `crates/cli`.
- Keep firmware runtime state fixed-capacity, explicit, and reconnect-safe.
- Preserve the existing build, flash, and board-stability workflow from workspace bring-up.
