#[allow(unused_variables)]
#[path = "../exercises/ex11_first_excess.rs"]
mod exercise;

use exercise::first_excess;

#[test]
fn stops_at_the_first_excess() {
    assert_eq!(
        first_excess(&[Some(4), None, Some(10), Some(8), Some(17)], 5),
        Some(10)
    );
}

#[test]
fn equality_is_within_the_limit() {
    assert_eq!(first_excess(&[Some(3), None, Some(1), Some(3)], 3), None);
}

#[test]
fn zero_can_be_a_real_reading() {
    assert_eq!(
        first_excess(&[None, Some(-4), Some(0), Some(2)], -1),
        Some(0)
    );
}

#[test]
fn empty_input_has_no_excess() {
    assert_eq!(first_excess(&[], -10), None);
    assert_eq!(first_excess(&[None, None], -10), None);
}
