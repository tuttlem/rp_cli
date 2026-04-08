# Contract: CLI Runtime Core

This contract defines the expected input, output, and failure behavior for the
transport-agnostic CLI core introduced by the CLI Core feature.

## Preconditions

- A complete input line is available from a transport or host harness.
- A command registry has been initialized with at least the minimum command set
  required to validate the runtime core.
- The caller can consume formatted output returned by the runtime.

## Input Contract

The runtime accepts:

- One complete input line at a time
- Deterministic tokenization based on whitespace-separated command syntax
- Empty or whitespace-only lines without crashing or panicking

Expected behavior:

- The first token is treated as the command name.
- Remaining tokens are treated as ordered arguments.
- Empty normalized input produces a predictable non-crashing response.

## Registry Contract

The runtime must support:

- Registration of named command definitions
- Lookup of command definitions by command name
- Retrieval of command metadata needed for future discoverability

Expected behavior:

- Registered commands resolve predictably.
- Unknown commands return explicit `err: ...` output.

## Result Contract

Command execution must produce formatted output with these rules:

- Success begins with `ok`
- Failure begins with `err: `
- Additional output, if any, follows the primary status in a deterministic order

Expected behavior:

- Identical input and runtime state produce identical output.
- Parse failures, lookup failures, and command validation failures all surface as
  explicit failures without panic.

## Firmware Integration Contract

Firmware integration must support:

- Passing a complete line from the USB console into the CLI core
- Receiving the formatted runtime output and writing it back to the console
- Reusing the same runtime behavior that host tests exercise

Expected behavior:

- Firmware does not duplicate parser, registry, or dispatch logic.
- The transport layer remains responsible only for line collection and output
  emission.

## Failure Contract

- Empty input must not crash the runtime.
- Unknown commands must return explicit `err: ...` output.
- Invalid arguments must return explicit `err: ...` output.
- Runtime errors must not require transport-specific recovery logic to preserve
  prompt responsiveness.
