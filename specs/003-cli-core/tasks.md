# Tasks: CLI Core

**Input**: Design documents from `/specs/003-cli-core/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/cli-runtime-contract.md, quickstart.md

**Tests**: Host tests are required for parser behavior, command registration,
dispatch behavior, and `ok` / `err: <message>` formatting. Firmware validation is
limited to the integration seam and a hardware spot check.

**Organization**: Tasks are grouped by user story so the parser/dispatch loop,
deterministic result behavior, and firmware integration seam can be implemented
and verified incrementally.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel with other `[P]` tasks in the same phase when files do not overlap
- **[Story]**: User story label for story phases only
- Every task includes an exact file path or command target path

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create the CLI core module and test layout inside the existing workspace.

- [X] T001 Create CLI core source structure in `crates/cli/src/parser.rs`, `crates/cli/src/registry.rs`, `crates/cli/src/runtime.rs`, `crates/cli/src/result.rs`, and `crates/cli/src/commands/mod.rs`
- [X] T002 Create host test files in `crates/cli/tests/parser.rs`, `crates/cli/tests/registry.rs`, and `crates/cli/tests/runtime.rs`
- [X] T003 Update `crates/cli/src/lib.rs` to expose the planned CLI core modules and remove the placeholder-only scaffold

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Establish the shared runtime types and registration boundaries that all user stories depend on.

**CRITICAL**: No user story work can begin until this phase is complete.

- [X] T004 Define the structured command result surface with `ok` and `err: <message>` formatting in `crates/cli/src/result.rs`
- [X] T005 [P] Define the parsed command line model and deterministic whitespace-token parser surface in `crates/cli/src/parser.rs`
- [X] T006 [P] Define command definitions, metadata, and lookup behavior in `crates/cli/src/registry.rs`
- [X] T007 Define the transport-agnostic runtime entry point and line-in/result-out interface in `crates/cli/src/runtime.rs`
- [X] T008 Update `crates/cli/src/lib.rs` to re-export the parser, registry, result, and runtime boundaries used by host tests and firmware integration

**Checkpoint**: The CLI crate has explicit parser, registry, result, and runtime surfaces ready for story implementation.

---

## Phase 3: User Story 1 - Run the Core Command Loop (Priority: P1) MVP

**Goal**: Turn complete input lines into real parser, dispatch, execution, and structured output behavior in `crates/cli`.

**Independent Test**: Run `cargo test -p cli` and confirm a registered validation command succeeds, unknown commands fail explicitly, and sequential input lines are answered in order.

### Tests for User Story 1

- [X] T009 [P] [US1] Add parser tests for command-name and ordered-argument extraction in `crates/cli/tests/parser.rs`
- [X] T010 [P] [US1] Add registry tests for registered and unknown command lookup in `crates/cli/tests/registry.rs`
- [X] T011 [P] [US1] Add runtime tests for successful dispatch and unknown-command failure in `crates/cli/tests/runtime.rs`

### Implementation for User Story 1

- [X] T012 [US1] Implement deterministic line parsing for complete input lines in `crates/cli/src/parser.rs`
- [X] T013 [US1] Implement command registration and lookup behavior in `crates/cli/src/registry.rs`
- [X] T014 [US1] Add the minimum runtime validation command definitions and help text in `crates/cli/src/commands/mod.rs`
- [X] T015 [US1] Implement the parser-dispatch-execution loop in `crates/cli/src/runtime.rs`
- [X] T016 [US1] Run `cargo test -p cli` and fix parser, registry, or dispatch issues in `crates/cli/src/` and `crates/cli/tests/`

**Checkpoint**: The host-buildable CLI crate can parse, dispatch, and execute the minimum command surface with structured output.

---

## Phase 4: User Story 2 - Keep Command Behavior Deterministic and Observable (Priority: P2)

**Goal**: Make whitespace handling, empty input, invalid arguments, and result formatting explicit and repeatable.

**Independent Test**: Run `cargo test -p cli` and confirm repeated whitespace, empty input, invalid arguments, and repeated command invocations all return deterministic `ok` / `err: ...` output.

### Tests for User Story 2

- [X] T017 [P] [US2] Add parser tests for empty input and repeated-whitespace normalization in `crates/cli/tests/parser.rs`
- [X] T018 [P] [US2] Add runtime tests for invalid arguments and deterministic repeated invocations in `crates/cli/tests/runtime.rs`
- [X] T019 [P] [US2] Add result-formatting tests for success and error output shape in `crates/cli/tests/runtime.rs`

### Implementation for User Story 2

- [X] T020 [US2] Implement empty-input and whitespace-normalization behavior in `crates/cli/src/parser.rs`
- [X] T021 [US2] Implement explicit argument validation and failure reporting in `crates/cli/src/commands/mod.rs`
- [X] T022 [US2] Implement final success and error formatting rules in `crates/cli/src/result.rs`
- [X] T023 [US2] Run `cargo test -p cli` and fix deterministic-behavior or formatting issues in `crates/cli/src/` and `crates/cli/tests/`

**Checkpoint**: The CLI core returns stable, explicit output for valid input, empty input, unknown commands, and invalid arguments.

---

## Phase 5: User Story 3 - Integrate the Core Without Hardware Leakage (Priority: P3)

**Goal**: Replace the firmware transport placeholder with the shared CLI core while keeping hardware concerns out of `crates/cli`.

**Independent Test**: Build `cli` on host, build firmware for RP2350, and confirm the firmware console routes completed lines through the shared CLI core without reintroducing HAL or USB dependencies into `crates/cli`.

### Implementation for User Story 3

- [X] T024 [US3] Add the firmware-facing CLI runtime entry point usage surface in `crates/cli/src/lib.rs`
- [X] T025 [US3] Replace the transport-only placeholder response path by calling the CLI core in `crates/firmware/src/usb_console.rs`
- [X] T026 [US3] Adjust firmware console prompt and line-completion handling to emit CLI core output in `crates/firmware/src/usb_console.rs`
- [X] T027 [US3] Run `cargo build -p cli` and verify `crates/cli/Cargo.toml` and `crates/cli/src/` remain free of RP2350, HAL, and USB dependencies
- [X] T028 [US3] Run `cargo firmware-build` and fix integration issues in `crates/firmware/src/usb_console.rs`, `crates/firmware/src/main.rs`, and `crates/cli/src/`
- [X] T029 [US3] Run the optional hardware spot check with `cargo firmware-run` and `cargo firmware-console` to confirm console output now comes from the CLI core

**Checkpoint**: Firmware uses the shared CLI core for complete lines while the CLI crate remains host-buildable and hardware-free.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final validation across host tests, firmware integration, and documentation alignment.

- [X] T030 Run `cargo fmt` for `crates/cli/src/`, `crates/cli/tests/`, and `crates/firmware/src/usb_console.rs`
- [X] T031 Run `cargo test -p cli`, `cargo build -p cli`, and `cargo firmware-build` to validate the final CLI core implementation
- [X] T032 Review `crates/cli/Cargo.toml`, `crates/cli/src/`, and `crates/firmware/src/usb_console.rs` to confirm parser, registry, and dispatch logic did not leak into transport-specific code
- [X] T033 Validate `README.md` and `specs/003-cli-core/quickstart.md` against `specs/003-cli-core/contracts/cli-runtime-contract.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 Setup**: No dependencies.
- **Phase 2 Foundational**: Depends on Phase 1 completion; blocks all user stories.
- **Phase 3 US1**: Depends on Phase 2; delivers the MVP parser-dispatch loop.
- **Phase 4 US2**: Depends on Phase 3 because deterministic formatting and edge-case handling extend the core runtime behavior.
- **Phase 5 US3**: Depends on Phase 4 so firmware integrates the finalized runtime behavior rather than an intermediate surface.
- **Phase 6 Polish**: Depends on all selected user stories being complete.

### User Story Dependencies

- **US1 Run the Core Command Loop**: Depends on the foundational parser, registry, result, and runtime surfaces from Phase 2.
- **US2 Keep Command Behavior Deterministic and Observable**: Depends on the working US1 loop because it refines the same parser and result path.
- **US3 Integrate the Core Without Hardware Leakage**: Depends on the finalized host-tested CLI core from US1 and US2 before wiring it into firmware.

### Within Each User Story

- **US1**: Write parser, registry, and runtime tests first; implement the parser, registry, validation command definitions, and runtime loop; then rerun host tests.
- **US2**: Add edge-case and formatting tests first; implement normalization, validation, and final result formatting; then rerun host tests.
- **US3**: Expose the firmware-facing runtime entry point, replace the firmware placeholder path, validate host and firmware builds, then run the hardware spot check.

---

## Parallel Opportunities

- T005 and T006 can run in parallel after T004 because they touch different CLI source files.
- T009, T010, and T011 can run in parallel because they target separate host test files.
- T017, T018, and T019 can run in parallel for the same reason.

## Parallel Example: User Story 1

```bash
Task: "T009 [P] [US1] Add parser tests for command-name and ordered-argument extraction in crates/cli/tests/parser.rs"
Task: "T010 [P] [US1] Add registry tests for registered and unknown command lookup in crates/cli/tests/registry.rs"
Task: "T011 [P] [US1] Add runtime tests for successful dispatch and unknown-command failure in crates/cli/tests/runtime.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 Setup.
2. Complete Phase 2 Foundational tasks.
3. Complete Phase 3 User Story 1.
4. Stop and validate `cargo test -p cli` for the core loop before moving on.

### Incremental Delivery

1. Complete Setup and Foundational phases.
2. Deliver US1 parser, registry, and dispatch MVP.
3. Deliver US2 deterministic formatting and edge-case behavior.
4. Deliver US3 firmware integration and hardware spot check.
5. Run Phase 6 final validation.

### Scope Guardrails

- Do not absorb the full built-in command roadmap into this feature.
- Keep RP2350, HAL, and USB dependencies out of `crates/cli`.
- Keep parser, registry, and dispatch behavior out of transport-specific firmware code.
- Preserve the constitution-required `ok` / `err: <message>` output rules and deterministic behavior.
