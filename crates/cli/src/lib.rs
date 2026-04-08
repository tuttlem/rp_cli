#![no_std]

pub mod commands;
pub mod parser;
pub mod registry;
pub mod result;
pub mod runtime;

pub use commands::VALIDATION_COMMANDS;
pub use parser::{ParseError, ParsedCommandLine};
pub use registry::{CommandDefinition, CommandRegistry};
pub use result::{CommandResult, CommandStatus, FormattedOutput};
pub use runtime::CliRuntime;
