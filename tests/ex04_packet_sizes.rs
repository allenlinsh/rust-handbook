#[allow(unused_variables)]
#[path = "../exercises/ex04_packet_sizes.rs"]
mod exercise;

use exercise::packet_sizes;

#[test]
fn short_tail() {
    assert_eq!(packet_sizes(10, 4), [4, 4, 2]);
}

#[test]
fn exact_fit() {
    assert_eq!(packet_sizes(6, 3), [3, 3]);
}

#[test]
fn small_payload() {
    assert_eq!(packet_sizes(2, 8), [2]);
}

#[test]
fn no_payload_or_capacity() {
    assert!(packet_sizes(0, 7).is_empty());
    assert!(packet_sizes(5, 0).is_empty());
}
