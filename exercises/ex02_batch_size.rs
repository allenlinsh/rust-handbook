//! 02 · Choose a batch size
//!
//! Predict the result of the final ticket example with 7 requests, 4 seats
//! and a closed desk. The size check runs first.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-02
//!
//! Return how many waiting jobs to start. Start none while paused.
//! Otherwise respect both the number waiting and the batch limit.
//! For example, `batch_size(9, 4, false)` returns 4.
//!
//! https://doc.rust-lang.org/book/ch03-05-control-flow.html#if-expressions

pub fn batch_size(waiting: u32, limit: u32, paused: bool) -> u32 {
    if waiting > limit {
        limit
    } else {
        waiting
    }
}
