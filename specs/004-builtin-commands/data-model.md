# Data Model: Builtin Commands

## Builtin Command Definition

Represents a registered CLI command exposed through the shared runtime.

**Fields**
- `name`: command name used for dispatch, such as `help`, `sys`, or `led`
- `help_text`: short human-facing description used by `help`
- `usage`: accepted command shape, such as `led <on|off|status>`
- `executor`: command handler invoked by the runtime

**Validation Rules**
- `name` must be unique within the registry
- `help_text` must be concise and stable enough for `help` output
- `usage` must describe the accepted argument shape for explicit error reporting

## Command Context

Represents the non-parser runtime data that builtin commands need in order to
produce deterministic results without owning hardware details.

**Fields**
- `system_status`: snapshot or provider for the fields returned by `sys`
- `led_service`: explicit interface for querying and changing LED state

**Relationships**
- Supplied by firmware when constructing the CLI runtime
- Shared across builtin command executors

**Validation Rules**
- Must be fully initialized before the runtime accepts input
- Must not expose RP2350/HAL/USB types through the `cli` crate API

## System Status Surface

Represents the fixed set of fields returned by `sys`.

**Fields**
- `runtime`: stable runtime identifier, for example `rp_cli`
- `transport`: active command transport, for example `usb-cdc`
- `led`: current observable LED state

**Validation Rules**
- Field set and order must remain fixed for deterministic output
- Values must be available without dynamic allocation

## LED State Surface

Represents the observable LED state exposed to operators.

**States**
- `off`
- `on`

**Transitions**
- `led on`: `off -> on`, `on -> on`
- `led off`: `on -> off`, `off -> off`
- `led status`: no state transition

**Validation Rules**
- State must reflect the last successful command-driven hardware update
- Idempotent requests still return `ok`

## Platform LED Service Boundary

Represents the firmware-owned interface that converts command requests into GPIO
operations without leaking hardware dependencies into `crates/cli`.

**Responsibilities**
- Apply LED state changes to the board LED
- Report the currently tracked LED state
- Surface hardware write failures as explicit command errors

**Validation Rules**
- Must be the only path that mutates LED hardware state in this feature
- Must be injectable or replaceable for host-side command tests
