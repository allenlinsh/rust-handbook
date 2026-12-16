#[allow(unused_variables)]
#[path = "../exercises/ex14_offsets.rs"]
mod exercise;

use exercise::offsets;

#[test]
fn skips_ticks_before_the_origin() {
    assert_eq!(offsets(&[1, 15, 9, 17], 10), vec![5, 7]);
}

#[test]
fn the_origin_itself_has_offset_zero() {
    assert_eq!(offsets(&[5], 5), vec![0]);
}

#[test]
fn keeps_input_order_and_duplicates() {
    assert_eq!(offsets(&[30, 24, 30], 20), vec![10, 4, 10]);
}

#[test]
fn no_qualifying_ticks_produce_an_empty_vector() {
    assert!(offsets(&[], 0).is_empty());
    assert!(offsets(&[1, 2], 3).is_empty());
}
