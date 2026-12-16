//! 21 · Join two workers
//!
//! Predict the pair when you join left then right. Left returns 6. Right
//! finishes first and returns 1.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-21
//!
//! Start a thread that owns its input vector and returns its sum.
//! In sum_pair, start both workers before joining either one. Return
//! their sums in left-to-right order. An empty vector sums to zero.
//! Assume sums fit in i64 and workers finish successfully.
//! For example, sum_pair(vec![3, 4], vec![-2]) returns (7, -2).
//!
//! https://doc.rust-lang.org/book/ch16-01-threads.html

use std::thread::JoinHandle;

pub fn start_sum(values: Vec<i64>) -> JoinHandle<i64> {
    todo!()
}

pub fn sum_pair(left: Vec<i64>, right: Vec<i64>) -> (i64, i64) {
    todo!()
}
