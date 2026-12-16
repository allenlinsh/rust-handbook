//! 05 · Hand off a job list
//!
//! Predict what `ready` holds after `stamp(batch)` takes `["cover"]` by value
//! and appends `"seal"`. Can you still read `batch`?
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-05
//!
//! Append each incoming job to the end of the pending list and return it.
//! Move the strings without cloning. Keep duplicates and the order in both
//! lists. Joining `["a"]` and `["b", "a"]` gives `["a", "b", "a"]`.
//!
//! https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#ownership-and-functions

pub fn handoff(pending: Vec<String>, incoming: Vec<String>) -> Vec<String> {
    pending
}
