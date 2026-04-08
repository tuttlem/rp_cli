use cli::{
    BUILTIN_COMMANDS, CliRuntime, CommandContext, CommandResult, CommandStatus, LedService,
    LedState, SystemStatus,
};

#[derive(Copy, Clone)]
struct FakeLedService {
    state: LedState,
    fail: bool,
}

impl FakeLedService {
    fn new() -> Self {
        Self {
            state: LedState::Off,
            fail: false,
        }
    }
}

impl LedService for FakeLedService {
    fn state(&self) -> Result<LedState, &'static str> {
        if self.fail {
            Err("led hardware unavailable")
        } else {
            Ok(self.state)
        }
    }

    fn set_state(&mut self, state: LedState) -> Result<(), &'static str> {
        if self.fail {
            Err("led hardware unavailable")
        } else {
            self.state = state;
            Ok(())
        }
    }
}

fn runtime<'a>(led: &'a mut FakeLedService) -> CliRuntime<'static, 'a> {
    CliRuntime::new(
        &BUILTIN_COMMANDS,
        CommandContext::new(SystemStatus::new("rp_cli", "usb-cdc"), led),
    )
}

#[test]
fn runtime_dispatches_help_command() {
    let mut led = FakeLedService::new();
    let output = runtime(&mut led).handle_line("help");

    assert_eq!(
        output.as_deref(),
        Some(
            "ok\r\nhelp - List available commands\r\nsys - Report basic runtime status\r\nled - Control and inspect the board LED"
        )
    );
}

#[test]
fn runtime_reports_unknown_commands_explicitly() {
    let mut led = FakeLedService::new();
    let output = runtime(&mut led).handle_line("missing");

    assert_eq!(output.as_deref(), Some("err: unknown command: missing"));
}

#[test]
fn runtime_returns_none_for_empty_input() {
    let mut led = FakeLedService::new();
    let output = runtime(&mut led).handle_line("   ");

    assert!(output.is_none());
}

#[test]
fn runtime_reports_help_argument_errors() {
    let mut led = FakeLedService::new();
    let output = runtime(&mut led).handle_line("help extra");

    assert_eq!(output.as_deref(), Some("err: help takes no arguments"));
}

#[test]
fn runtime_reports_system_status() {
    let mut led = FakeLedService::new();
    let output = runtime(&mut led).handle_line("sys");

    assert_eq!(
        output.as_deref(),
        Some("ok\r\nruntime: rp_cli\r\ntransport: usb-cdc\r\nled: off")
    );
}

#[test]
fn runtime_reports_led_status() {
    let mut led = FakeLedService::new();
    let output = runtime(&mut led).handle_line("led status");

    assert_eq!(output.as_deref(), Some("ok\r\noff"));
}

#[test]
fn runtime_updates_led_state() {
    let mut led = FakeLedService::new();
    let mut runtime = runtime(&mut led);

    let on = runtime.handle_line("led on");
    let status = runtime.handle_line("led status");

    assert_eq!(on.as_deref(), Some("ok"));
    assert_eq!(status.as_deref(), Some("ok\r\non"));
}

#[test]
fn runtime_reports_led_usage_errors() {
    let mut led = FakeLedService::new();
    let output = runtime(&mut led).handle_line("led blink");

    assert_eq!(output.as_deref(), Some("err: usage: led <on|off|status>"));
}

#[test]
fn runtime_maps_led_hardware_failures() {
    let mut led = FakeLedService {
        state: LedState::Off,
        fail: true,
    };
    let output = runtime(&mut led).handle_line("led on");

    assert_eq!(output.as_deref(), Some("err: led hardware unavailable"));
}

#[test]
fn runtime_is_deterministic_for_repeated_invocations() {
    let mut led = FakeLedService::new();
    let mut runtime = runtime(&mut led);

    let first = runtime.handle_line("sys");
    let second = runtime.handle_line("sys");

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
