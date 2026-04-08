use cli::{ParseError, ParsedCommandLine};

#[test]
fn parser_extracts_command_name_and_arguments_in_order() {
    let parsed = ParsedCommandLine::parse("ping alpha beta").expect("parse should succeed");

    assert_eq!(parsed.command_name(), Some("ping"));
    assert_eq!(parsed.arguments(), ["alpha", "beta"]);
}

#[test]
fn parser_normalizes_repeated_whitespace() {
    let parsed = ParsedCommandLine::parse("  ping   alpha   beta  ").expect("parse should succeed");

    assert_eq!(parsed.command_name(), Some("ping"));
    assert_eq!(parsed.arguments(), ["alpha", "beta"]);
}

#[test]
fn parser_treats_whitespace_only_input_as_empty() {
    let parsed = ParsedCommandLine::parse("   ").expect("parse should succeed");

    assert!(parsed.is_empty());
    assert_eq!(parsed.command_name(), None);
    assert!(parsed.arguments().is_empty());
}

#[test]
fn parser_rejects_too_many_tokens() {
    let parsed = ParsedCommandLine::parse("a b c d e f g h i");

    assert_eq!(parsed, Err(ParseError::TooManyTokens));
}
