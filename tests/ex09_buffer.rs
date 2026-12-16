#[allow(unused_variables)]
#[path = "../exercises/ex09_buffer.rs"]
mod exercise;

use exercise::Buffer;

#[test]
fn reservations_accumulate_up_to_capacity() {
    let mut buffer = Buffer {
        used: 1,
        capacity: 8,
    };
    assert!(buffer.reserve(3));
    assert_eq!(buffer.used, 4);
    assert!(buffer.reserve(4));
    assert_eq!(buffer.used, 8);
    assert_eq!(buffer.capacity, 8);
}

#[test]
fn rejection_leaves_the_buffer_unchanged() {
    let mut buffer = Buffer {
        used: 7,
        capacity: 10,
    };
    assert!(!buffer.reserve(4));
    assert_eq!((buffer.used, buffer.capacity), (7, 10));
}

#[test]
fn zero_bytes_fit_even_when_full() {
    let mut buffer = Buffer {
        used: 5,
        capacity: 5,
    };
    assert!(buffer.reserve(0));
    assert_eq!(buffer.used, 5);
    assert!(!buffer.reserve(1));
}

#[test]
fn checking_a_huge_request_is_safe() {
    let mut buffer = Buffer {
        used: 1,
        capacity: usize::MAX,
    };
    assert!(!buffer.reserve(usize::MAX));
    assert_eq!(buffer.used, 1);
}
