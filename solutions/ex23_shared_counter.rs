//! Keep the read and write under one lock so no update can slip between them.

use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

pub fn add_batch(counter: Arc<Mutex<u64>>, batch: Vec<u64>) -> JoinHandle<()> {
    thread::spawn(move || {
        let subtotal: u64 = batch.into_iter().sum();
        *counter.lock().unwrap() += subtotal;
    })
}
