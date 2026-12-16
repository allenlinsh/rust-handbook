#[allow(unused_variables)]
#[path = "../exercises/ex02_batch_size.rs"]
mod exercise;

use exercise::batch_size;

#[test]
fn short_queue() {
    assert_eq!(batch_size(2, 5, false), 2);
}

#[test]
fn long_queue() {
    assert_eq!(batch_size(9, 4, false), 4);
}

#[test]
fn pause_overrides_limit() {
    assert_eq!(batch_size(7, 4, true), 0);
}

#[test]
fn empty_or_disabled() {
    assert_eq!(batch_size(0, 4, false), 0);
    assert_eq!(batch_size(4, 0, false), 0);
}
