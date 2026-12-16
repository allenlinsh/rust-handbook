//! Skip missing readings and stop at the first real value above the limit.

pub fn first_excess(readings: &[Option<i32>], limit: i32) -> Option<i32> {
    for &reading in readings {
        match reading {
            Some(value) if value > limit => return Some(value),
            _ => continue,
        }
    }
    None
}
