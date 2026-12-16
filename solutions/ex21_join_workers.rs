//! Each handle keeps the identity of its worker, regardless of finish order.

use std::thread::{self, JoinHandle};

pub fn start_sum(values: Vec<i64>) -> JoinHandle<i64> {
    thread::spawn(move || values.into_iter().sum())
}

pub fn sum_pair(left: Vec<i64>, right: Vec<i64>) -> (i64, i64) {
    let a = start_sum(left);
    let b = start_sum(right);
    (a.join().unwrap(), b.join().unwrap())
}
