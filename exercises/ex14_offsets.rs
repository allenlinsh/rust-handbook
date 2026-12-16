//! 14 · Compute time offsets
//!
//! Predict what next() returns and what collect() has left for [0, 3, 1, 4]
//! after keeping values at least 2 and doubling them.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-14
//!
//! Use filter, map and collect to return each tick minus origin, skipping
//! ticks earlier than origin. Keep duplicates and preserve input order.
//!
//! For [12, 8, 10, 12] and origin 10, return [2, 0, 2].
//!
//! https://doc.rust-lang.org/book/ch13-02-iterators.html

pub fn offsets(ticks: &[u32], origin: u32) -> Vec<u32> {
    todo!()
}
