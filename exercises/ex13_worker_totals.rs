//! 13 · Total bytes by worker
//!
//! Predict the counts after adding red, blue, red, red to an empty map.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-13
//!
//! Each record is a pair (worker ID, bytes). Return a map from each observed
//! ID to its total bytes, including workers that only report zero. Use
//! u64::from(bytes) to widen each value before adding it.
//!
//! The pattern &(id, bytes) unpacks a borrowed pair into two numbers.
//! For [(7, 5), (2, 4), (7, 8)], worker 7 has 13 bytes and worker 2 has 4.
//!
//! https://doc.rust-lang.org/book/ch08-03-hash-maps.html#updating-a-value-based-on-the-old-value

use std::collections::HashMap;

pub fn worker_totals(records: &[(u16, u32)]) -> HashMap<u16, u64> {
    todo!()
}
