# Implementation Plan: [FEATURE]

**Branch**: `[###-feature-name]` | **Date**: [DATE] | **Spec**: [link]
**Input**: Feature specification from `/specs/[###-feature-name]/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/plan-template.md` for the execution workflow.

## Summary

[Extract from feature spec: primary requirement + technical approach from research]

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: [e.g., Rust 2024 or NEEDS CLARIFICATION]
**Primary Dependencies**: [e.g., embedded-hal, rp2350 HAL, heapless, or N/A]
**Storage**: [if applicable, e.g., static memory, flash, RAM state, or N/A]
**Testing**: [e.g., cargo test host parser/registry/execution tests or NEEDS CLARIFICATION]
**Target Platform**: [e.g., RP2350 over USB CDC/UART plus host test harness or NEEDS CLARIFICATION]
**Project Type**: [embedded command runtime/CLI shell or NEEDS CLARIFICATION]
**Performance Goals**: [e.g., responsive rp> prompt, bounded command latency, minimal allocations, or NEEDS CLARIFICATION]
**Constraints**: [e.g., deterministic behavior, no production panics, transport-agnostic CLI, static memory preference, or NEEDS CLARIFICATION]
**Scale/Scope**: [e.g., number of commands, transports, state surfaces, hardware services, or NEEDS CLARIFICATION]

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Command Interface**: Every new capability is exposed through a named command
  with help text, arguments, and `ok` / `err: <message>` result behavior.
- **Parser and Dispatch Determinism**: The plan preserves
  `input -> parser -> command dispatch -> execution -> output` and avoids hidden
  randomness, timing-dependent behavior, and implicit side effects.
- **Explicit State**: State that affects command behavior is observable and
  controlled through commands, with no hidden global mutable dependencies.
- **Layer Separation**: Transport, console, parser, registry, command execution,
  and platform services remain separate; CLI behavior is not USB-specific.
- **Host-Testable Core**: Parser, registry, and command execution changes include
  host tests without RP2350 hardware; hardware access is isolated behind
  interfaces.
- **Runtime Safety**: Production paths report explicit errors and do not panic;
  commands remain responsive and minimize allocations where practical.

## Project Structure

### Documentation (this feature)

```text
specs/[###-feature]/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)
<!--
  ACTION REQUIRED: Replace the placeholder tree below with the concrete layout
  for this feature. Delete unused options and expand the chosen structure with
  real paths (e.g., src/parser, src/commands/led.rs). The delivered plan must
  not include Option labels.
-->

```text
src/
├── console/
├── parser/
├── registry/
├── commands/
├── platform/
└── main.rs

tests/
├── parser/
├── registry/
├── commands/
└── integration/
```

**Structure Decision**: [Document the selected structure and reference the real
directories captured above]

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |
