use crate::{
    context::LedState,
    registry::CommandDefinition,
    result::{CommandResult, FormattedOutput, push_truncated},
};

fn help_command(
    arguments: &[&str],
    definitions: &[CommandDefinition],
    _context: &mut crate::CommandContext<'_>,
) -> CommandResult {
    if !arguments.is_empty() {
        return CommandResult::err("help takes no arguments");
    }

    let mut body = FormattedOutput::new();

    for (index, definition) in definitions.iter().enumerate() {
        if index > 0 {
            push_truncated(&mut body, "\r\n");
        }
        push_truncated(&mut body, definition.name());
        push_truncated(&mut body, " - ");
        push_truncated(&mut body, definition.help_text());
    }

    CommandResult::ok_message(body.as_str())
}

fn sys_command(
    arguments: &[&str],
    _definitions: &[CommandDefinition],
    context: &mut crate::CommandContext<'_>,
) -> CommandResult {
    if !arguments.is_empty() {
        return CommandResult::err("sys takes no arguments");
    }

    let led_state = match context.led_state() {
        Ok(state) => state,
        Err(message) => return CommandResult::err(message),
    };

    let status = context.system_status();
    let mut body = FormattedOutput::new();
    push_truncated(&mut body, "runtime: ");
    push_truncated(&mut body, status.runtime());
    push_truncated(&mut body, "\r\ntransport: ");
    push_truncated(&mut body, status.transport());
    push_truncated(&mut body, "\r\nled: ");
    push_truncated(&mut body, led_state.as_str());

    CommandResult::ok_message(body.as_str())
}

fn led_command(
    arguments: &[&str],
    _definitions: &[CommandDefinition],
    context: &mut crate::CommandContext<'_>,
) -> CommandResult {
    if arguments.len() != 1 {
        return CommandResult::err("usage: led <on|off|status>");
    }

    match arguments[0] {
        "on" => match context.set_led_state(LedState::On) {
            Ok(()) => CommandResult::ok(),
            Err(message) => CommandResult::err(message),
        },
        "off" => match context.set_led_state(LedState::Off) {
            Ok(()) => CommandResult::ok(),
            Err(message) => CommandResult::err(message),
        },
        "status" => match context.led_state() {
            Ok(state) => CommandResult::ok_message(state.as_str()),
            Err(message) => CommandResult::err(message),
        },
        _ => CommandResult::err("usage: led <on|off|status>"),
    }
}

pub const BUILTIN_COMMANDS: [CommandDefinition; 3] = [
    CommandDefinition::new("help", "List available commands", "help", help_command),
    CommandDefinition::new("sys", "Report basic runtime status", "sys", sys_command),
    CommandDefinition::new(
        "led",
        "Control and inspect the board LED",
        "led <on|off|status>",
        led_command,
    ),
];
