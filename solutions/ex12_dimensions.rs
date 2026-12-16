//! Each ? gives the next line a parsed number or returns the error immediately.

use std::num::ParseIntError;

pub fn dimensions(width: &str, height: &str) -> Result<(u16, u16), ParseIntError> {
    let width = width.trim().parse()?;
    let height = height.trim().parse()?;
    Ok((width, height))
}
