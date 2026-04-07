# Feature Specification: [FEATURE NAME]

**Feature Branch**: `[###-feature-name]`
**Created**: [DATE]
**Status**: Draft
**Input**: User description: "$ARGUMENTS"

## User Scenarios & Testing *(mandatory)*

<!--
  IMPORTANT: User stories should be PRIORITIZED as user journeys ordered by importance.
  Each user story/journey must be INDEPENDENTLY TESTABLE - meaning if you implement just ONE of them,
  you should still have a viable MVP (Minimum Viable Product) that delivers value.

  Assign priorities (P1, P2, P3, etc.) to each story, where P1 is the most critical.
  Think of each story as a standalone slice of functionality that can be:
  - Developed independently
  - Tested independently
  - Deployed independently
  - Demonstrated to users independently
-->

### User Story 1 - [Brief Title] (Priority: P1)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently - e.g., "Can be fully tested by [specific action] and delivers [specific value]"]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]
2. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

### User Story 2 - [Brief Title] (Priority: P2)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

### User Story 3 - [Brief Title] (Priority: P3)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right edge cases.
-->

- What happens when input is empty, malformed, too long, or has unexpected
  whitespace?
- How does the command return `err: <message>` for invalid arguments or hardware
  service failures?
- What state changes are observable before and after command execution?
- Does any behavior depend on time, randomness, transport, or hardware availability?

## Requirements *(mandatory)*

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: System MUST expose [specific capability] through one or more named
  CLI commands.
- **FR-002**: Each command MUST define help text, accepted arguments, success
  output, and error output.
- **FR-003**: System MUST return `ok` for successful command execution and
  `err: <message>` for command failures.
- **FR-004**: System MUST make any state that affects command behavior observable
  through commands.
- **FR-005**: System MUST preserve deterministic parser and dispatch behavior for
  [specific capability].
- **FR-006**: System MUST keep hardware-specific behavior behind platform-service
  interfaces when [specific capability] touches RP2350 hardware.

*Example of marking unclear requirements:*

- **FR-007**: System MUST expose state via [NEEDS CLARIFICATION: state inspection command not specified]
- **FR-008**: System MUST use [NEEDS CLARIFICATION: USB CDC, UART, host harness, or multiple transports?]

### Key Entities *(include if feature involves data)*

- **[Command]**: [Name, arguments, help text, success output, error output]
- **[State Surface]**: [Observable state, controlling command, invariants]
- **[Platform Service]**: [Hardware boundary, host-test fake behavior, failure modes]

## Success Criteria *(mandatory)*

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: [Measurable command behavior, e.g., "`led on` returns `ok` and makes LED state observable"]
- **SC-002**: [Measurable deterministic behavior, e.g., "The same input and state produce identical output in host tests"]
- **SC-003**: [Measurable reliability behavior, e.g., "Invalid command arguments return err without panic in 100% of covered cases"]
- **SC-004**: [Measurable operational behavior, e.g., "The prompt remains responsive after command completion"]

## Assumptions

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right assumptions based on reasonable defaults
  chosen when the feature description did not specify certain details.
-->

- [Assumption about target operators, e.g., "Operators interact through rp> over USB CDC initially"]
- [Assumption about scope boundaries, e.g., "UART transport is out of scope for this feature"]
- [Assumption about state/environment, e.g., "State is RAM-only unless flash persistence is specified"]
- [Dependency on existing system/service, e.g., "Requires the existing platform timer service"]
