use cli::{CommandRegistry, VALIDATION_COMMANDS};

#[test]
fn registry_finds_registered_commands() {
    let registry = CommandRegistry::new(&VALIDATION_COMMANDS);

    let ping = registry.find("ping");

    assert!(ping.is_some());
    assert_eq!(
        ping.map(|command| command.help_text()),
        Some("Return a validation response")
    );
}

#[test]
fn registry_returns_none_for_unknown_commands() {
    let registry = CommandRegistry::new(&VALIDATION_COMMANDS);

    assert!(registry.find("missing").is_none());
}
