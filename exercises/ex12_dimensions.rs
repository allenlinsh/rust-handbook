//! 12 · Parse image dimensions
//!
//! Predict which calls return Ok(true), Ok(false) or Err when is_even parses
//! "0", "7" and "-2" as u16.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-12
//!
//! Trim each field and parse it as a u16 using parse(). Use ? to return the
//! first ParseIntError, checking width before height. Zero is valid.
//!
//! dimensions(" 80 ", "24") returns Ok((80, 24)). The pair stores width first.
//!
//! https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#propagating-errors

use std::num::ParseIntError;

pub fn dimensions(width: &str, height: &str) -> Result<(u16, u16), ParseIntError> {
    todo!()
}
