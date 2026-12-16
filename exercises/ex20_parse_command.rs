//! 20 · Parse a command
//!
//! Predict which error "SET x y" produces if a parser checks for two fields
//! before converting the second field to a number.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-20
//!
//! Split the command on whitespace. Accept STOP alone or RUN followed
//! by one positive count. Return Unknown for an empty line or unknown
//! verb. For a known verb, check the number of fields first (Arity).
//! Then use parse::<u32>() and return Count on a bad number or zero.
//! For example, "RUN 3" gives Ok(Command::Run(3)).
//!
//! https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html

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
    todo!()
}
