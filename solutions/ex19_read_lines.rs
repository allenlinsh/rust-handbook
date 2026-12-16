//! Each line is a Result. The first error stops the count.

use std::io::{self, BufRead};

pub fn count_warnings(reader: impl BufRead) -> io::Result<usize> {
    let mut count = 0;
    for line in reader.lines() {
        if line?.starts_with("WARN ") {
            count += 1;
        }
    }
    Ok(count)
}
