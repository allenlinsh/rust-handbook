#[allow(unused_variables)]
#[path = "../exercises/ex21_join_workers.rs"]
mod exercise;

use exercise::{start_sum, sum_pair};

#[test]
fn runs_the_sum_on_a_worker_thread() {
    let worker = start_sum(vec![10, -3]);
    assert_ne!(worker.thread().id(), std::thread::current().id());
    assert_eq!(worker.join().unwrap(), 7);
}

#[test]
fn keeps_input_order() {
    assert_eq!(sum_pair(vec![9, 4], vec![2]), (13, 2));
}

#[test]
fn handles_two_empty_inputs() {
    assert_eq!(sum_pair(vec![], vec![]), (0, 0));
}

#[test]
fn handles_negative_and_large_values() {
    assert_eq!(
        sum_pair(vec![-8, 2], vec![5_000_000_000]),
        (-6, 5_000_000_000)
    );
}
