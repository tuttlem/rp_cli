#![no_std]

pub mod commands;
pub mod context;
pub mod parser;
pub mod registry;
pub mod result;
pub mod runtime;

pub use commands::BUILTIN_COMMANDS;
pub use context::{CommandContext, LedService, LedState, SystemStatus};
pub use parser::{ParseError, ParsedCommandLine};
pub use registry::{CommandDefinition, CommandRegistry};
pub use result::{CommandResult, CommandStatus, FormattedOutput};
pub use runtime::CliRuntime;
