#[allow(unused_variables)]
#[path = "../exercises/ex20_parse_command.rs"]
mod exercise;

use exercise::{parse_command, Command, ParseError};

#[test]
fn accepts_known_commands_with_extra_whitespace() {
    assert_eq!(parse_command("  STOP\n"), Ok(Command::Stop));
    assert_eq!(parse_command("\tRUN   42 "), Ok(Command::Run(42)));
    assert_eq!(parse_command("RUN 4294967295"), Ok(Command::Run(u32::MAX)));
}

#[test]
fn rejects_missing_and_unknown_verbs() {
    for line in ["", "  ", "run 4", "START"] {
        assert_eq!(parse_command(line), Err(ParseError::Unknown), "{line:?}");
    }
}

#[test]
fn checks_arity_before_numbers() {
    for line in ["STOP 1", "RUN", "RUN x y"] {
        assert_eq!(parse_command(line), Err(ParseError::Arity), "{line:?}");
    }
}

#[test]
fn requires_a_positive_u32() {
    for line in ["RUN 0", "RUN -1", "RUN a", "RUN 4294967296"] {
        assert_eq!(parse_command(line), Err(ParseError::Count), "{line:?}");
    }
}
