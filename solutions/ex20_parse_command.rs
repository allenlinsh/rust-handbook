//! Match the fields first. Only a well-shaped RUN needs a number.

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Stop,
    Run(u32),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Unknown,
    Arity,
    Count,
}

pub fn parse_command(line: &str) -> Result<Command, ParseError> {
    let fields: Vec<_> = line.split_whitespace().collect();
    match fields.as_slice() {
        ["STOP"] => Ok(Command::Stop),
        ["RUN", word] => match word.parse::<u32>() {
            Ok(n) if n > 0 => Ok(Command::Run(n)),
            _ => Err(ParseError::Count),
        },
        ["RUN" | "STOP", ..] => Err(ParseError::Arity),
        _ => Err(ParseError::Unknown),
    }
}
