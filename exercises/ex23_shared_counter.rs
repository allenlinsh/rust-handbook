//! 23 · Share a counter
//!
//! Predict the final counter if two workers add 5 and 8 to a shared 10,
//! each under one lock.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-23
//!
//! Start a worker that adds the sum of its batch to the shared counter.
//! Sum the batch locally. Hold the lock only while adding the subtotal.
//! Assume all sums fit in u64 and the lock is healthy.
//! For example, adding [3, 2] to an initial count of 7 leaves 12.
//!
//! https://doc.rust-lang.org/book/ch16-03-shared-state.html

use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub fn add_batch(counter: Arc<Mutex<u64>>, batch: Vec<u64>) -> JoinHandle<()> {
    todo!()
}
