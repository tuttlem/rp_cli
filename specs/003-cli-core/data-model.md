# Data Model: CLI Core

This feature adds the in-memory command-runtime model used by the parser,
registry, dispatch loop, and transport integration surface.

## Entity: ParsedCommandLine

**Fields**

- `raw_line`: complete input line as received from transport or host test
- `command_name`: first token after deterministic whitespace normalization
- `arguments`: ordered argument tokens following the command name
- `is_empty`: whether the normalized line contains no command tokens

**Relationships**

- Produced by `LineParser`
- Consumed by `CommandRuntime`

**Validation Rules**

- MUST preserve token ordering.
- MUST apply deterministic whitespace handling.
- MUST make empty-input detection explicit.
- MUST not depend on transport-specific behavior.

## Entity: CommandDefinition

**Fields**

- `name`: command identifier used for lookup
- `help_text`: human-readable description of the command purpose
- `argument_contract`: accepted argument shape for validation and future help
- `executor`: callable behavior for the command

**Relationships**

- Stored in `CommandRegistry`
- Invoked by `CommandRuntime`

**Validation Rules**

- MUST include name, help text, accepted arguments, and a result behavior.
- MUST remain self-contained and not depend on other commands.
- MUST expose deterministic success and error behavior.

## Entity: CommandRegistry

**Fields**

- `definitions`: registered command definitions
- `lookup_rules`: deterministic name resolution behavior

**Relationships**

- Owns `CommandDefinition`
- Queried by `CommandRuntime`

**Validation Rules**

- MUST resolve registered command names predictably.
- MUST return explicit unknown-command failures.
- MUST make registered command metadata available for future discoverability.

## Entity: CommandResult

**Fields**

- `status`: success or failure
- `message`: primary success or error line
- `additional_output`: optional additional lines following the primary status

**Relationships**

- Produced by command execution
- Formatted by `ResultFormatter`
- Returned through `CliRuntimeInterface`

**Validation Rules**

- Success formatting MUST begin with `ok`.
- Failure formatting MUST begin with `err: `.
- Output MUST remain deterministic for identical input and runtime state.

## Entity: CommandRuntime

**Fields**

- `parser`: line parser instance or surface
- `registry`: registered command definitions
- `formatter`: result formatting behavior

**Relationships**

- Consumes `ParsedCommandLine`
- Queries `CommandRegistry`
- Produces formatted `CommandResult`

**Validation Rules**

- MUST preserve the loop `input -> parser -> command dispatch -> execution -> output`.
- MUST return deterministic responses for empty input, unknown commands, and
  invalid arguments.
- MUST remain host-testable without RP2350 hardware.

## Entity: CliRuntimeInterface

**Fields**

- `input_line`: complete line passed in from a transport or host harness
- `formatted_output`: structured text returned to the caller

**Relationships**

- Implemented by `CommandRuntime`
- Called by firmware transport integration

**Validation Rules**

- MUST be transport-agnostic.
- MUST allow firmware to reuse host-tested core behavior unchanged.
- MUST not expose RP2350, HAL, or USB-specific types to `crates/cli`.
