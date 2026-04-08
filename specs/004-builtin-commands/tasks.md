# Tasks: Builtin Commands

**Input**: Design documents from `/specs/004-builtin-commands/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Include host tests whenever a task changes parser, command registry,
command execution, explicit state, or hardware service interfaces. Hardware
verification is required for the LED command path and final console behavior.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Align planning artifacts, command inventory, and test surfaces for builtin-command implementation

- [X] T001 Review current validation-command runtime surfaces in `crates/cli/src/lib.rs`, `crates/cli/src/commands/mod.rs`, and `crates/cli/src/runtime.rs`
- [X] T002 Review firmware integration seams for command context handoff in `crates/firmware/src/main.rs` and `crates/firmware/src/usb_console.rs`
- [X] T003 [P] Add any needed builtin-command verification clarifications to `specs/004-builtin-commands/quickstart.md`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Establish the shared command-context and platform boundary required by all builtin commands

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T004 Define shared command-context, system-status, and LED-state types in `crates/cli/src/lib.rs`
- [X] T005 [P] Extend command execution signatures and registry plumbing for command context in `crates/cli/src/registry.rs`
- [X] T006 [P] Update runtime construction and dispatch to pass command context in `crates/cli/src/runtime.rs`
- [X] T007 [P] Add host test scaffolding for context-aware command execution in `crates/cli/tests/runtime.rs`
- [X] T008 Define the firmware-owned LED service and system-status provider boundary in `crates/firmware/src/main.rs`
- [X] T009 Rework `crates/firmware/src/usb_console.rs` to construct the CLI runtime with the shared command context instead of `VALIDATION_COMMANDS`
- [X] T010 Remove the autonomous blink loop and convert the board LED to explicit command-owned state in `crates/firmware/src/main.rs`

**Checkpoint**: Foundation ready - builtin commands can now be implemented and tested independently

---

## Phase 3: User Story 1 - Discover Available Commands (Priority: P1) 🎯 MVP

**Goal**: Make the shell self-describing with a real builtin `help` listing

**Independent Test**: Run `cargo test -p cli` and confirm `help` returns `ok` plus `help`, `sys`, and `led` with stable purpose text; then verify the same output over `cargo firmware-console`

### Tests for User Story 1

- [X] T011 [P] [US1] Add host runtime tests for `help` success and invalid-argument errors in `crates/cli/tests/runtime.rs`
- [X] T012 [P] [US1] Add host registry tests for builtin command registration and ordering in `crates/cli/tests/registry.rs`

### Implementation for User Story 1

- [X] T013 [P] [US1] Replace validation-command definitions with builtin command definitions in `crates/cli/src/commands/mod.rs`
- [X] T014 [US1] Update public command exports from `VALIDATION_COMMANDS` to the builtin command registry in `crates/cli/src/lib.rs`
- [X] T015 [US1] Implement `help` argument validation and registry-backed formatted output in `crates/cli/src/commands/mod.rs`
- [X] T016 [US1] Verify firmware prompt flow still emits builtin `help` output correctly in `crates/firmware/src/usb_console.rs`

**Checkpoint**: User Story 1 should now provide a self-describing command surface on host and hardware

---

## Phase 4: User Story 2 - Inspect Basic System State (Priority: P2)

**Goal**: Add a deterministic `sys` command that reports the minimal runtime status surface

**Independent Test**: Run `cargo test -p cli` and confirm `sys` returns `ok` with fixed `runtime`, `transport`, and `led` fields and rejects extra arguments; then confirm the same field set over the USB CDC console

### Tests for User Story 2

- [X] T017 [P] [US2] Add host runtime tests for `sys` output shape, field ordering, and argument errors in `crates/cli/tests/runtime.rs`
- [X] T018 [P] [US2] Add host command-format regression coverage for deterministic `sys` output in `crates/cli/tests/runtime.rs`

### Implementation for User Story 2

- [X] T019 [P] [US2] Add the `sys` command definition and help text in `crates/cli/src/commands/mod.rs`
- [X] T020 [US2] Implement `sys` output formatting from command-context status data in `crates/cli/src/commands/mod.rs`
- [X] T021 [US2] Populate the runtime and transport status fields from firmware-owned context in `crates/firmware/src/main.rs`
- [X] T022 [US2] Ensure `sys` output remains stable through the USB console integration in `crates/firmware/src/usb_console.rs`

**Checkpoint**: User Stories 1 and 2 should now work independently with deterministic host and firmware output

---

## Phase 5: User Story 3 - Control and Observe the LED (Priority: P3)

**Goal**: Expose board LED control and observable LED state through `led on`, `led off`, and `led status`

**Independent Test**: Run `cargo test -p cli` for command validation and deterministic status behavior, then flash firmware, run `cargo firmware-console`, and verify `led on`, `led off`, and `led status` match the physical LED state

### Tests for User Story 3

- [X] T023 [P] [US3] Add host runtime tests for `led on`, `led off`, `led status`, and invalid subcommands in `crates/cli/tests/runtime.rs`
- [X] T024 [P] [US3] Add host runtime tests for idempotent LED transitions and hardware-error mapping in `crates/cli/tests/runtime.rs`

### Implementation for User Story 3

- [X] T025 [P] [US3] Add the `led` command definition and usage metadata in `crates/cli/src/commands/mod.rs`
- [X] T026 [US3] Implement `led on`, `led off`, and `led status` command execution against the LED service boundary in `crates/cli/src/commands/mod.rs`
- [X] T027 [US3] Implement firmware LED state tracking and GPIO update methods in `crates/firmware/src/main.rs`
- [X] T028 [US3] Wire LED command results and state reads through the command context in `crates/firmware/src/usb_console.rs`
- [ ] T029 [US3] Perform hardware verification of `led on`, `led off`, and `led status` using the flow in `specs/004-builtin-commands/quickstart.md`

**Checkpoint**: All builtin commands should now be functional and independently testable

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final verification, documentation, and cleanup across all builtin commands

- [X] T030 [P] Update user-facing command examples and deferred-scope notes in `README.md`
- [X] T031 [P] Update feature task completion state in `specs/004-builtin-commands/tasks.md`
- [X] T032 Run `cargo test -p cli` and `cargo build -p cli` for the host-buildable command core in `crates/cli/`
- [X] T033 Run `cargo firmware-build` and `cargo build -p firmware --target riscv32imac-unknown-none-elf` for firmware integration in `crates/firmware/`
- [X] T034 Run `cargo fmt` and fix any formatting drift in `crates/cli/` and `crates/firmware/`
- [ ] T035 Perform final console verification of `help`, `sys`, and `led` via `cargo firmware-console`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phases 3-5)**: Depend on Foundational completion
- **Polish (Phase 6)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Starts after Foundational completion and provides the MVP command inventory surface
- **User Story 2 (P2)**: Starts after Foundational completion and depends only on shared command context, not on US1 implementation details beyond shared registry plumbing
- **User Story 3 (P3)**: Starts after Foundational completion and depends on the shared LED service boundary and command context established in Phase 2

### Within Each User Story

- Host tests required by the constitution should fail before implementation changes are considered complete
- Command definitions and usage metadata come before final registry export cleanup
- Firmware wiring follows the command behavior it exposes
- Hardware validation comes after host tests and firmware builds pass

### Parallel Opportunities

- T005, T006, and T007 can run in parallel after T004
- T011 and T012 can run in parallel for US1
- T017 and T018 can run in parallel for US2
- T023 and T024 can run in parallel for US3
- T030 and T031 can run in parallel during polish

---

## Parallel Example: User Story 1

```bash
# Launch host verification tasks for User Story 1 together:
Task: "Add host runtime tests for help success and invalid-argument errors in crates/cli/tests/runtime.rs"
Task: "Add host registry tests for builtin command registration and ordering in crates/cli/tests/registry.rs"

# Launch independent implementation tasks for User Story 1 together:
Task: "Replace validation-command definitions with builtin command definitions in crates/cli/src/commands/mod.rs"
Task: "Update public command exports from VALIDATION_COMMANDS to the builtin command registry in crates/cli/src/lib.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Verify `help` on host and over the existing USB CDC console
5. Demo the self-describing command surface before expanding command coverage

### Incremental Delivery

1. Complete Setup + Foundational to establish context-aware command execution
2. Add User Story 1 and verify `help`
3. Add User Story 2 and verify `sys`
4. Add User Story 3 and verify LED control on hardware
5. Finish polish tasks and rerun the full verification flow

### Parallel Team Strategy

1. Complete Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1 (`help`)
   - Developer B: User Story 2 (`sys`)
   - Developer C: User Story 3 (`led`)
3. Integrate all three command surfaces, then finish polish and hardware verification

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story is written to be independently testable after the shared foundation is in place
- Avoid hidden LED state changes outside the command path
- Avoid leaking RP2350, HAL, or USB details into `crates/cli`
- Keep command output in the established `ok` / `err: <message>` format
