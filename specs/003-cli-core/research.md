# Research: CLI Core

## Decision: Keep the full parser, registry, and dispatch loop in `crates/cli`

Implement the parser, command definition surface, command registry, command
runtime entry point, and result formatting inside `crates/cli`, leaving firmware
to pass complete lines in and emit returned output.

**Rationale**: The constitution requires transport-agnostic layering and a
host-testable core. The already-shipped USB console currently owns placeholder
responses in firmware; moving real runtime behavior into `crates/cli` prevents
transport duplication and keeps the core reusable for future UART and host
harness use.

**Alternatives considered**:

- Keep parser or dispatch logic in firmware: rejected because it would leak
  transport and hardware concerns into the command core.
- Build separate host and firmware command runtimes: rejected because behavior
  would drift and violate deterministic expectations.

## Decision: Parse lines as a command name plus ordered whitespace-delimited arguments

Use a deterministic line parser that trims leading and trailing whitespace,
collapses repeated internal whitespace as token separators, preserves token
ordering, and treats the first token as the command name.

**Rationale**: The current roadmap needs a simple, human-first command shape like
`led on`, `rng`, and `sys`. A strict whitespace-token parser is easy to explain,
easy to test, and sufficient for the first command-runtime slice.

**Alternatives considered**:

- Add quoting, escaping, or shell-like syntax now: rejected because it increases
  parser complexity before the basic command runtime is proven.
- Treat the full line as opaque command text: rejected because command registry
  and argument validation need a structured parse output.

## Decision: Represent command behavior through explicit command definitions

Define each command by its name, help text, argument expectations, and execution
function, then register those definitions in a dedicated registry surface.

**Rationale**: The constitution requires every command to have a name, help text,
accepted arguments, and a result. An explicit definition model makes that
metadata testable and prepares the project for the later `help` and
`builtin-commands` features without entangling commands with one another.

**Alternatives considered**:

- Use ad hoc `match` statements over command strings only: rejected because help
  text and argument metadata would be scattered and hard to test.
- Implement a dynamic plugin model now: rejected because it is beyond current
  scope and adds unnecessary complexity.

## Decision: Use a structured command result type that formats into `ok` / `err: ...`

Represent command execution outcomes as a typed result surface that can be
formatted into the constitution-required text output for transports.

**Rationale**: The CLI core needs deterministic output formatting across host
tests and firmware integration. A typed result keeps command logic separate from
transport string handling while ensuring every outcome can be rendered into the
required operational format.

**Alternatives considered**:

- Return preformatted strings directly from commands: rejected because parse,
  validation, and execution concerns become harder to test separately.
- Let firmware format errors and successes: rejected because it duplicates core
  logic across transports.

## Decision: Add only the minimum runtime validation commands in this feature

Include only the smallest command set needed to prove parser, registry, dispatch,
and result formatting end to end, leaving the broader command inventory for the
later `builtin-commands` feature.

**Rationale**: The spec explicitly forbids silently absorbing the broader built-in
command roadmap. The core needs at least one successful registered command path
and one explicit unknown-command path, but not a full operational shell yet.

**Alternatives considered**:

- Ship the full initial command set now: rejected because it conflates core
  runtime work with command-surface growth.
- Keep only unknown-command behavior and no success path: rejected because the
  runtime would not yet prove successful dispatch.

## Decision: Replace firmware placeholder responses by calling the CLI runtime interface

Change the firmware USB console to hand off completed lines to a shared CLI
runtime entry point and emit the returned formatted output.

**Rationale**: This is the only way to prove that the firmware console is backed
by the same parser/dispatch core exercised in host tests. It also closes the gap
between the transport feature and the runtime-core feature without moving parser
logic into firmware.

**Alternatives considered**:

- Keep placeholder responses in firmware until `builtin-commands`: rejected
  because the transport would continue to bypass the real core loop.
- Move the entire runtime into firmware first and extract later: rejected because
  it would work against the architecture boundary the project is trying to establish.
