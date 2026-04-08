use crate::{
    context::CommandContext,
    parser::{ParseError, ParsedCommandLine},
    registry::{CommandDefinition, CommandRegistry},
    result::FormattedOutput,
};

pub struct CliRuntime<'a, 'ctx> {
    registry: CommandRegistry<'a>,
    context: CommandContext<'ctx>,
}

impl<'a, 'ctx> CliRuntime<'a, 'ctx> {
    pub const fn new(definitions: &'a [CommandDefinition], context: CommandContext<'ctx>) -> Self {
        Self {
            registry: CommandRegistry::new(definitions),
            context,
        }
    }

    pub fn registry(&self) -> CommandRegistry<'a> {
        self.registry
    }

    pub fn handle_line(&mut self, line: &str) -> Option<FormattedOutput> {
        let parsed = match ParsedCommandLine::parse(line) {
            Ok(parsed) => parsed,
            Err(ParseError::TooManyTokens) => {
                return Some(crate::result::CommandResult::err("too many tokens").format());
            }
        };

        if parsed.is_empty() {
            return None;
        }

        let Some(command_name) = parsed.command_name() else {
            return None;
        };

        let Some(definition) = self.registry.find(command_name) else {
            let mut message = FormattedOutput::new();
            crate::result::push_truncated(&mut message, "unknown command: ");
            crate::result::push_truncated(&mut message, command_name);
            return Some(crate::result::CommandResult::err(message.as_str()).format());
        };

        Some(
            definition
                .execute(
                    parsed.arguments(),
                    self.registry.definitions(),
                    &mut self.context,
                )
                .format(),
        )
    }
}
