use crate::{context::CommandContext, result::CommandResult};

pub type CommandExecutor =
    fn(&[&str], &[CommandDefinition], &mut CommandContext<'_>) -> CommandResult;

#[derive(Copy, Clone)]
pub struct CommandDefinition {
    name: &'static str,
    help_text: &'static str,
    usage: &'static str,
    executor: CommandExecutor,
}

impl CommandDefinition {
    pub const fn new(
        name: &'static str,
        help_text: &'static str,
        usage: &'static str,
        executor: CommandExecutor,
    ) -> Self {
        Self {
            name,
            help_text,
            usage,
            executor,
        }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn help_text(&self) -> &'static str {
        self.help_text
    }

    pub fn usage(&self) -> &'static str {
        self.usage
    }

    pub fn execute(
        &self,
        arguments: &[&str],
        definitions: &[CommandDefinition],
        context: &mut CommandContext<'_>,
    ) -> CommandResult {
        (self.executor)(arguments, definitions, context)
    }
}

#[derive(Copy, Clone)]
pub struct CommandRegistry<'a> {
    definitions: &'a [CommandDefinition],
}

impl<'a> CommandRegistry<'a> {
    pub const fn new(definitions: &'a [CommandDefinition]) -> Self {
        Self { definitions }
    }

    pub fn definitions(&self) -> &'a [CommandDefinition] {
        self.definitions
    }

    pub fn find(&self, name: &str) -> Option<&'a CommandDefinition> {
        self.definitions
            .iter()
            .find(|definition| definition.name == name)
    }
}
