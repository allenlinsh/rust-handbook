//! 19 · Read a log
//!
//! Predict the number of blank lines in "a\n\nb\r\n\n".
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-19
//!
//! Read one line at a time. Count lines starting with the exact prefix
//! "WARN " at column zero. Propagate the first read or UTF-8 error.
//! For example, "WARN full\n INFO ok\nWARN slow" gives Ok(2).
//!
//! https://doc.rust-lang.org/std/io/trait.BufRead.html#method.lines

use std::io::{self, BufRead};

pub fn count_warnings(reader: impl BufRead) -> io::Result<usize> {
    todo!()
}
