use crate::{
    registry::CommandDefinition,
    result::{CommandResult, FormattedOutput, push_truncated},
};

fn help_command(arguments: &[&str], definitions: &[CommandDefinition]) -> CommandResult {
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

fn ping_command(arguments: &[&str], _definitions: &[CommandDefinition]) -> CommandResult {
    if !arguments.is_empty() {
        return CommandResult::err("ping takes no arguments");
    }

    CommandResult::ok_message("pong")
}

pub const VALIDATION_COMMANDS: [CommandDefinition; 2] = [
    CommandDefinition::new("help", "List available commands", "help", help_command),
    CommandDefinition::new("ping", "Return a validation response", "ping", ping_command),
];
