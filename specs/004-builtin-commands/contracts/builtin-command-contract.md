# Contract: Builtin Command Behavior

## Transport Contract

- Input remains one complete line at a time from the existing firmware console
- Output remains `ok` or `err: <message>` followed by optional command data
- Prompt behavior remains owned by firmware and is not changed by this feature

## Registered Commands

### `help`

**Usage**
```text
help
```

**Success**
```text
ok
help - List available commands
sys - Report basic runtime status
led - Control and inspect the board LED
```

**Errors**
```text
err: help takes no arguments
```

### `sys`

**Usage**
```text
sys
```

**Success**
```text
ok
runtime: rp_cli
transport: usb-cdc
led: off
```

`led` reflects the currently tracked LED state. Field order is fixed.

**Errors**
```text
err: sys takes no arguments
```

### `led`

**Usage**
```text
led on
led off
led status
```

**Success**

`led on`
```text
ok
```

`led off`
```text
ok
```

`led status`
```text
ok
off
```

`led status` returns the observable state body as a single token: `on` or `off`.

**Errors**
```text
err: usage: led <on|off|status>
err: led hardware unavailable
```

Unsupported subcommands and missing arguments map to the usage error. Hardware
write or read failures map to the hardware error.
