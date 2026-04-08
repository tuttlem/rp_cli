# Data Model: USB CDC Console

This feature has no persistent storage model. The relevant entities are the
firmware-owned console transport, session lifecycle, and line-oriented input and
output surfaces.

## Entity: UsbCdcConsoleSession

**Fields**

- `usb_device`: configured RP2350 USB CDC device instance
- `serial_port`: CDC ACM serial class instance
- `state`: current `SessionState`
- `prompt_pending`: whether the next successful ready transition must emit `rp>`
- `line_buffer`: fixed-capacity buffer for the current input line
- `rx_chunk`: temporary USB receive buffer

**Relationships**

- Owns `SessionState`
- Owns zero or one in-progress `ConsoleInputLine`
- Produces `ConsoleOutputFrame`

**Validation Rules**

- MUST stay entirely within `crates/firmware`.
- MUST continue polling USB transport even when no host terminal is attached.
- MUST survive host disconnect and reconnect without requiring a reset or reflash.
- MUST emit the prompt when a session becomes ready for input.

## Entity: SessionState

**Fields**

- `Disconnected`: no active host terminal session
- `Connected`: USB enumerated and polled, but host terminal not yet ready for line I/O
- `Ready`: host terminal session active and prompt/input path usable

**Relationships**

- Owned by `UsbCdcConsoleSession`
- Governs when `ConsoleOutputFrame` prompt text may be emitted

**State Transitions**

- `Disconnected -> Connected`: USB CDC enumerates and firmware polling is active
- `Connected -> Ready`: host opens the terminal session and DTR indicates the console is active
- `Ready -> Disconnected`: host closes the terminal or disconnects
- `Ready -> Ready`: complete line is handled and the prompt is re-issued

**Validation Rules**

- Transition handling MUST be deterministic and reconnect-safe.
- Ready state MUST correspond to an operator-observable usable prompt.
- Disconnect MUST NOT panic or corrupt pending session state.

## Entity: ConsoleInputLine

**Fields**

- `bytes`: bounded ASCII/UTF-8 byte sequence accumulated from USB input
- `terminated`: whether a full line ending has been observed
- `source_order`: the order bytes were received in the active session

**Relationships**

- Buffered by `UsbCdcConsoleSession`
- Converted into a placeholder command-runtime response in this feature

**Validation Rules**

- MUST preserve byte order until a full line is complete.
- MUST treat `\\r`, `\\n`, and `\\r\\n` as line endings predictably.
- MUST bound capacity and handle overflow explicitly rather than corrupting state.
- Partial lines MUST remain buffered until completion or session reset.

## Entity: ConsoleOutputFrame

**Fields**

- `kind`: prompt, placeholder response, or transport-visible error text
- `content`: UTF-8 text written to the CDC session
- `terminator`: newline policy appropriate to the console output

**Relationships**

- Produced by `UsbCdcConsoleSession`
- Visible to the operator through the host serial terminal

**Validation Rules**

- Prompt output MUST use `rp>`.
- Placeholder command-runtime output MUST remain explicit and deterministic.
- Output ordering MUST remain consistent with completed input lines and session transitions.

## Entity: FirmwareUsbTransportBoundary

**Fields**

- `crate_path`: `crates/firmware`
- `usb_dependencies`: `usb-device`, `usbd-serial`, HAL USB bus support
- `public_surface`: firmware-local module boundary consumed by `main.rs`

**Relationships**

- Contains `UsbCdcConsoleSession`
- Must not leak into `CliCrateBoundary`

**Validation Rules**

- MUST isolate RP2350, HAL, and USB specifics from `crates/cli`.
- MUST preserve the future ability to swap or add transports without redefining
  parser or command core behavior.

## Entity: CliCrateBoundary

**Fields**

- `crate_path`: `crates/cli`
- `dependencies`: host-safe only
- `feature_scope`: unchanged in this spec

**Relationships**

- Separate from `FirmwareUsbTransportBoundary`
- Future owner of parser, command registry, and dispatch specs

**Validation Rules**

- MUST continue to build on host.
- MUST NOT gain RP2350, HAL, or USB dependencies in this feature.
- MUST NOT gain premature parser or command implementations in this feature.
