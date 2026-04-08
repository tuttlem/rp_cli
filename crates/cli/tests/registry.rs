use cli::{BUILTIN_COMMANDS, CommandRegistry};

#[test]
fn registry_finds_registered_commands() {
    let registry = CommandRegistry::new(&BUILTIN_COMMANDS);

    let help = registry.find("help");

    assert!(help.is_some());
    assert_eq!(
        help.map(|command| command.help_text()),
        Some("List available commands")
    );
}

#[test]
fn registry_returns_none_for_unknown_commands() {
    let registry = CommandRegistry::new(&BUILTIN_COMMANDS);

    assert!(registry.find("missing").is_none());
}
