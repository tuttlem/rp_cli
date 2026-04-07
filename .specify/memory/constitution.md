<!--
Sync Impact Report
Version change: template -> 1.0.0
Modified principles:
- Principle 1 placeholder -> I. Command Is the Interface
- Principle 2 placeholder -> II. Deterministic Parser and Dispatch Core
- Principle 3 placeholder -> III. Explicit, Observable State
- Principle 4 placeholder -> IV. Layered and Transport-Agnostic Architecture
- Principle 5 placeholder -> V. Host-Testable Safety and Reliability
Added sections:
- Architecture and Command Constraints
- Development Workflow and Quality Gates
- Governance
Removed sections:
- Placeholder template examples and comments
Templates requiring updates:
- updated: .specify/templates/plan-template.md
- updated: .specify/templates/spec-template.md
- updated: .specify/templates/tasks-template.md
- not present: .specify/templates/commands/*.md
- reviewed: .specify/templates/agent-file-template.md
- reviewed: .specify/templates/checklist-template.md
Follow-up TODOs:
- None
-->
# rp_cli Constitution

## Core Principles

### I. Command Is the Interface
All runtime functionality MUST be exposed through commands. There MUST be no hidden
control paths for operational capabilities. If the device can perform an action or
report state, a user or host system MUST be able to access that capability through
the CLI.

Rationale: rp_cli is a command runtime and control surface. A complete command
interface keeps the system inspectable, scriptable, and operationally coherent.

### II. Deterministic Parser and Dispatch Core
The system core MUST remain the loop `input -> parser -> command dispatch ->
execution -> output`. Parsing, dispatch, and command execution MUST be simple,
deterministic, and testable. Commands MUST avoid hidden randomness,
timing-dependent results, and implicit side effects unless the command explicitly
documents and requests them.

Rationale: the parser and dispatch loop is the heart of rp_cli. Predictable behavior
is required for embedded reliability and host-driven automation.

### III. Explicit, Observable State
Runtime state MUST be observable through commands and controlled through commands.
State that influences command behavior MUST NOT be invisible to the operator.
Mutable state MUST be passed through explicit context or isolated service
interfaces rather than introduced as hidden global dependencies.

Rationale: explicit state makes the device debuggable, repeatable, and safe to
operate from both humans and host systems.

### IV. Layered and Transport-Agnostic Architecture
Transport, console, parser, command registry, command execution, and platform
services MUST remain separate layers. CLI behavior MUST NOT depend on USB CDC and
MUST be runnable over USB, UART, and a host test harness. Hardware access MUST be
isolated behind interfaces and MUST NOT leak into parser or command registry logic.

Rationale: transport independence and hardware isolation keep the command runtime
portable across RP2350 targets and testable without hardware.

### V. Host-Testable Safety and Reliability
Parser logic, command registry behavior, and command execution logic MUST be
host-testable without RP2350 hardware. Runtime production paths MUST fail
predictably with explicit `err: <message>` output and MUST NOT panic. Hardware
failures MUST be reported through command results without corrupting state.

Rationale: embedded systems need failures that are explicit and recoverable. A
host-testable core provides rapid validation before hardware integration.

## Architecture and Command Constraints

rp_cli is an interactive, stateful, extensible, deterministic command-driven
embedded runtime for RP2350. It is designed to feel like a minimal operating
system, not a toy CLI.

The operational interface MUST use a consistent prompt of `rp>`. Command success
MUST return `ok` followed by optional data. Command failure MUST return
`err: <message>`. Command behavior, naming, arguments, and output MUST remain
stable unless changed through an explicit constitution-compliant amendment or
feature plan.

Each command MUST have a name, help text, accepted arguments, and a result. The
system MUST provide a `help` command that lists available commands and their
purpose. Commands MUST be human-first: easy to type, easy to understand, and
consistent with examples such as `led on`, `led off`, `rng`, and `sys`.

Commands MUST be self-contained modules with a single responsibility and MUST NOT
depend on other commands. New commands MUST be addable without modifying existing
command implementations except where shared registry or interface declarations
require additive updates.

The implementation MUST minimize allocations and SHOULD prefer static memory where
practical for the embedded target. Commands MUST remain responsive and MUST NOT
block the system unnecessarily. The architecture MAY allow future async command
execution and background tasks, but the initial execution model is synchronous.

rp_cli is a shell, a control surface, and a command runtime. It is not a
general-purpose operating system, a UI framework, or a scripting language until a
future constitution-compliant feature explicitly adds that capability.

## Development Workflow and Quality Gates

Every feature plan MUST describe how the feature preserves the parser-dispatch
loop, transport separation, explicit state, command output format, and host-testable
core. Any violation MUST be documented in the plan's Complexity Tracking table with
a simpler alternative that was rejected for a concrete reason.

Feature specifications MUST identify user-visible commands, expected `ok` and
`err: <message>` behavior, observable state changes, and deterministic edge cases.
Features that add or change parser, registry, command execution, or hardware
interfaces MUST include host-testable validation tasks.

Implementation tasks MUST separate parser, registry, command execution, console or
transport, and platform-service work when those layers are affected. Tasks MUST
include host tests for parser, command registry, and command execution changes.
Tasks that touch hardware MUST keep hardware interaction behind interfaces and
include a host-side fake, mock, or boundary test where feasible.

When a design decision arises, choose simplicity, determinism, and operational
clarity over cleverness, abstraction, and hidden behavior.

## Governance

This constitution supersedes conflicting project practices and feature guidance.
Specs, plans, tasks, and reviews MUST comply with the principles above. If a
feature cannot comply, the plan MUST document the violation, justification, and
migration path before implementation proceeds.

Amendments require an explicit constitution update that documents the reason for
change, updates impacted templates or runtime guidance, and records the semantic
version change in the Sync Impact Report.

Versioning follows semantic versioning. MAJOR increments apply to backward
incompatible governance or principle removals or redefinitions. MINOR increments
apply to new principles, new sections, or materially expanded guidance. PATCH
increments apply to clarifications, wording fixes, and non-semantic refinements.

Compliance review is required during planning and after design. Reviews MUST check
for command exposure, deterministic behavior, explicit state, layer separation,
transport independence, structured output, host-testable core logic, and predictable
failure behavior.

**Version**: 1.0.0 | **Ratified**: 2026-04-08 | **Last Amended**: 2026-04-08
