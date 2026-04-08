# Tasks: Workspace Bring-Up

**Input**: Design documents from `/specs/001-workspace-bring-up/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/build-flash-workflow.md, quickstart.md

**Tests**: The feature requests build, flash, and hardware verification. No parser,
registry, command execution, or CLI tests are generated because those components
are explicitly deferred.

**Organization**: Tasks are grouped by user story so firmware bring-up, workspace
boundary validation, and contributor reproduction documentation can be completed
and verified incrementally.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel with other `[P]` tasks in the same phase when files do not overlap
- **[Story]**: User story label for story phases only
- Every task includes an exact file path or command target path

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Convert the repository from a single root package into the planned workspace skeleton.

- [X] T001 Create workspace directories in `.cargo/`, `crates/cli/src/`, and `crates/firmware/src/`
- [X] T002 Convert root `Cargo.toml` from a package manifest into a workspace manifest with members `crates/cli` and `crates/firmware`
- [X] T003 Remove obsolete root binary `src/main.rs` after the workspace member crates are represented in `Cargo.toml`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Add shared target, firmware linking, and dependency foundations that block all story work.

**CRITICAL**: No user story work can begin until this phase is complete.

- [X] T004 Create `.cargo/config.toml` with `firmware-build`, `firmware-run`, target rustflags, and `picotool load -u -v -x -t elf` runner
- [X] T005 Adapt RP2350 linker scripts from `/home/michael/src/embedded/rp_hsm/firmware/` into `crates/firmware/memory.x` and `crates/firmware/rp235x_riscv.x`
- [X] T006 Create `crates/firmware/build.rs` to emit `memory.x` and `rp235x_riscv.x` into the linker search path
- [X] T007 Create `crates/firmware/Cargo.toml` with a minimal firmware binary, Rust 2024 workspace metadata, `rp235x-hal`, `embedded-hal`, `panic-halt`, and `rp-binary-info`

**Checkpoint**: Workspace and firmware build foundations exist; user story implementation can begin.

---

## Phase 3: User Story 1 - Bring Up Firmware on Hardware (Priority: P1) MVP

**Goal**: Build, flash, and run a minimal RP2350 firmware image that blinks the board LED.

**Independent Test**: From a clean checkout with prerequisites installed, run `cargo firmware-build`, run `cargo firmware-run` on a connected RP2350 board, and observe a visible repeatable LED blink.

### Implementation for User Story 1

- [X] T008 [US1] Implement a minimal `no_std` RP2350 LED blink entrypoint in `crates/firmware/src/main.rs`
- [X] T009 [US1] Ensure `crates/firmware/src/main.rs` initializes only board, GPIO LED, and a visible delay loop without CLI, USB CDC, serial console, HSM, crypto, protocol, or host-tool logic
- [X] T010 [US1] Run `cargo firmware-build` and fix any build or linker issues in `crates/firmware/src/main.rs` and `crates/firmware/Cargo.toml`
- [X] T011 [US1] Run `cargo firmware-run` on RP2350 hardware and fix LED blink behavior in `crates/firmware/src/main.rs` if the device does not boot and blink
- [X] T012 [US1] Review `crates/firmware/Cargo.toml` to confirm firmware dependencies exclude USB CDC, serial console, HSM, cryptographic, protocol, and host-tool crates

**Checkpoint**: Firmware builds, flashes, boots, and blinks independently of CLI functionality.

---

## Phase 4: User Story 2 - Use a Clean Workspace Structure (Priority: P2)

**Goal**: Keep platform-independent command runtime scaffolding separate from embedded firmware work.

**Independent Test**: Inspect workspace membership and run `cargo build -p cli`; the cli crate builds on host without RP2350, HAL, USB, firmware-only, HSM, crypto, protocol, or host-tool dependencies.

### Implementation for User Story 2

- [X] T013 [P] [US2] Create a minimal library manifest with no dependencies in `crates/cli/Cargo.toml`
- [X] T014 [P] [US2] Create minimal placeholder library content without parser, command trait, or dispatch code in `crates/cli/src/lib.rs`
- [X] T015 [US2] Run `cargo build -p cli` and fix host-build or dependency-boundary issues in `crates/cli/Cargo.toml` and `crates/cli/src/lib.rs`
- [X] T016 [US2] Run `cargo metadata --no-deps` and fix workspace membership issues in root `Cargo.toml`

**Checkpoint**: The cli crate is host-buildable and isolated from firmware dependencies.

---

## Phase 5: User Story 3 - Reproduce the Workflow Without rp_hsm Context (Priority: P3)

**Goal**: Provide self-contained contributor documentation for prerequisites, build, flash, verification, and deferred scope.

**Independent Test**: A developer can follow only rp_cli documentation from a clean checkout to identify prerequisites, build `cli`, build firmware, flash with picotool, and verify LED blink.

### Implementation for User Story 3

- [X] T017 [US3] Create `README.md` with rp_cli workspace purpose, `crates/cli`, `crates/firmware`, and supported RP2350 board assumptions
- [X] T018 [US3] Add prerequisite and setup instructions for Rust target support and picotool in `README.md`
- [X] T019 [US3] Add host build, firmware build, firmware flash, and LED verification commands from `specs/001-workspace-bring-up/quickstart.md` into `README.md`
- [X] T020 [US3] Add intentionally deferred items `usb-cdc-console`, `cli-core`, `builtin-commands`, parser, dispatch, command trait, USB CDC, serial console, and command implementations to `README.md`

**Checkpoint**: A new contributor can reproduce the workflow without reading rp_hsm.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final validation across workspace, firmware, documentation, and scope boundaries.

- [X] T021 Run `cargo fmt` for `crates/firmware/src/main.rs` and `crates/cli/src/lib.rs`
- [X] T022 Run `cargo build -p cli` and update `Cargo.lock` if dependency resolution changed
- [X] T023 Run `cargo firmware-build` and update `Cargo.lock` if firmware dependency resolution changed
- [X] T024 Review `Cargo.toml`, `crates/firmware/Cargo.toml`, and `crates/cli/Cargo.toml` to confirm no unrelated rp_hsm host-tool, protocol, crypto, USB CDC, or serial console dependencies were introduced
- [X] T025 Validate `README.md` against `specs/001-workspace-bring-up/contracts/build-flash-workflow.md` and `specs/001-workspace-bring-up/quickstart.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 Setup**: No dependencies.
- **Phase 2 Foundational**: Depends on Phase 1 completion; blocks all user stories.
- **Phase 3 US1**: Depends on Phase 2; delivers MVP firmware bring-up.
- **Phase 4 US2**: Depends on Phase 2; can run in parallel with US1 after shared foundations.
- **Phase 5 US3**: Depends on Phase 2; should incorporate final commands after US1 and US2 validation.
- **Phase 6 Polish**: Depends on all selected user stories.

### User Story Dependencies

- **US1 Bring Up Firmware on Hardware**: Depends on workspace and firmware foundations from Phase 2.
- **US2 Use a Clean Workspace Structure**: Depends on workspace foundations from Phase 2; independent of the US1 blink implementation.
- **US3 Reproduce the Workflow Without rp_hsm Context**: Depends on Phase 2 and is most accurate after US1 and US2 validation commands are known to work.

### Within Each User Story

- **US1**: Implement firmware entrypoint, build firmware, flash hardware, then verify dependency scope.
- **US2**: Create cli manifest and library placeholder in parallel, then build and inspect workspace metadata.
- **US3**: Document purpose and prerequisites before commands, then document deferred scope.

---

## Parallel Opportunities

- After T002, T003 can be performed while T001-created directories are populated.
- After Phase 2, US1 and US2 can proceed in parallel because they primarily touch different crate directories.
- T013 and T014 can run in parallel because they touch different files in `crates/cli/`.
- T017 and T018 can be drafted together in `README.md` only if coordinated to avoid same-file conflicts; otherwise run sequentially.

## Parallel Example: User Story 2

```bash
Task: "T013 [P] [US2] Create a minimal library manifest with no dependencies in crates/cli/Cargo.toml"
Task: "T014 [P] [US2] Create minimal placeholder library content without parser, command trait, or dispatch code in crates/cli/src/lib.rs"
```

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 Setup.
2. Complete Phase 2 Foundational tasks.
3. Complete Phase 3 User Story 1.
4. Stop and validate `cargo firmware-build`, `cargo firmware-run`, and LED blink on hardware.

### Incremental Delivery

1. Complete Setup and Foundational phases.
2. Deliver US1 firmware blink proof.
3. Deliver US2 host-only cli crate boundary.
4. Deliver US3 self-contained contributor documentation.
5. Run Phase 6 final validation.

### Scope Guardrails

- Do not implement CLI parser, command dispatch, command trait, USB CDC, serial console, or command implementations in this feature.
- Do not copy rp_hsm HSM logic, cryptographic abstractions, host tools, protocol crates, or unrelated modules.
- Keep firmware code minimal and focused on board initialization, LED GPIO, and a visible delay loop.
