#[allow(unused_variables)]
#[path = "../exercises/ex23_shared_counter.rs"]
mod exercise;

use exercise::add_batch;
use std::sync::{Arc, Mutex};

#[test]
fn adds_to_the_existing_counter() {
    let count = Arc::new(Mutex::new(5));
    let worker = add_batch(Arc::clone(&count), vec![1, 2, 4]);
    assert_ne!(worker.thread().id(), std::thread::current().id());
    worker.join().unwrap();
    assert_eq!(*count.lock().unwrap(), 12);
}

#[test]
fn empty_batch_preserves_the_counter() {
    let count = Arc::new(Mutex::new(9));
    add_batch(Arc::clone(&count), vec![]).join().unwrap();
    assert_eq!(*count.lock().unwrap(), 9);
}

#[test]
fn workers_contribute_to_one_counter() {
    let count = Arc::new(Mutex::new(10));
    let a = add_batch(Arc::clone(&count), vec![1, 3]);
    let b = add_batch(Arc::clone(&count), vec![7, 8]);
    a.join().unwrap();
    b.join().unwrap();
    assert_eq!(*count.lock().unwrap(), 29);
}

#[test]
fn independent_counters_stay_separate() {
    let first = Arc::new(Mutex::new(0));
    let second = Arc::new(Mutex::new(0));
    let a = add_batch(Arc::clone(&first), vec![9]);
    let b = add_batch(Arc::clone(&second), vec![2]);
    a.join().unwrap();
    b.join().unwrap();
    assert_eq!(*first.lock().unwrap(), 9);
    assert_eq!(*second.lock().unwrap(), 2);
}
