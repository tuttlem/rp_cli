use cli::{CliRuntime, CommandResult, CommandStatus, VALIDATION_COMMANDS};

fn runtime() -> CliRuntime<'static> {
    CliRuntime::new(&VALIDATION_COMMANDS)
}

#[test]
fn runtime_dispatches_registered_validation_command() {
    let output = runtime().handle_line("ping");

    assert_eq!(output.as_deref(), Some("ok\r\npong"));
}

#[test]
fn runtime_reports_unknown_commands_explicitly() {
    let output = runtime().handle_line("missing");

    assert_eq!(output.as_deref(), Some("err: unknown command: missing"));
}

#[test]
fn runtime_returns_none_for_empty_input() {
    let output = runtime().handle_line("   ");

    assert!(output.is_none());
}

#[test]
fn runtime_reports_invalid_arguments() {
    let output = runtime().handle_line("ping now");

    assert_eq!(output.as_deref(), Some("err: ping takes no arguments"));
}

#[test]
fn runtime_is_deterministic_for_repeated_invocations() {
    let runtime = runtime();

    let first = runtime.handle_line("ping");
    let second = runtime.handle_line("ping");

    assert_eq!(first, second);
}

#[test]
fn command_result_formats_success_and_error_outputs() {
    let ok = CommandResult::ok_message("pong");
    let err = CommandResult::err("bad input");

    assert_eq!(ok.status(), CommandStatus::Ok);
    assert_eq!(ok.format().as_str(), "ok\r\npong");
    assert_eq!(err.status(), CommandStatus::Err);
    assert_eq!(err.format().as_str(), "err: bad input");
}
