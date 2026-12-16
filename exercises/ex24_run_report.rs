//! 24 · Merge worker logs
//!
//! Predict which bins have conflicting colors. The first log has A red
//! and B blue. The second log has A blue and B blue.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-24
//!
//! Each string is one worker log. Every line is "PASS id" or "FAIL id",
//! with one space and a nonempty ID without whitespace. Assume valid logs.
//! Start a thread per log to parse its lines. Start all before joining.
//! Merge by ID. Repeated equal outcomes count once. Put IDs with both
//! outcomes in conflicts, sorted in ascending order, and omit them
//! from both counts. Tests check the report. Review thread use by hand.
//!
//! For example, "PASS a\nPASS b" and "FAIL b\nFAIL c" together give
//! one pass, one failure and conflicts ["b"].
//!
//! https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub passed: usize,
    pub failed: usize,
    pub conflicts: Vec<String>,
}

pub fn summarize(logs: Vec<String>) -> Report {
    todo!()
}
