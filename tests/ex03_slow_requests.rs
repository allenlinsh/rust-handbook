#[allow(unused_variables)]
#[path = "../exercises/ex03_slow_requests.rs"]
mod exercise;

use exercise::count_slow;

#[test]
fn strict_cutoff() {
    assert_eq!(count_slow(&[7, 10, 11], 10), 1);
}

#[test]
fn repeated_times() {
    assert_eq!(count_slow(&[20, 20, 20], 8), 3);
}

#[test]
fn empty_slice() {
    assert_eq!(count_slow(&[], 0), 0);
}

#[test]
fn zero_budget() {
    assert_eq!(count_slow(&[0, 1, 0, 2], 0), 2);
}
