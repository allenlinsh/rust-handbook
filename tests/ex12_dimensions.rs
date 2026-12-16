#[allow(unused_variables)]
#[path = "../exercises/ex12_dimensions.rs"]
mod exercise;

use exercise::dimensions;

#[test]
fn trims_both_fields_and_preserves_order() {
    assert_eq!(dimensions("  640 ", "\t480\n"), Ok((640, 480)));
}

#[test]
fn accepts_both_ends_of_the_u16_range() {
    assert_eq!(dimensions("0", "65535"), Ok((0, u16::MAX)));
}

#[test]
fn reports_the_width_error_first() {
    let empty = "".parse::<u16>().unwrap_err();
    assert_eq!(dimensions("  ", "bad"), Err(empty));
}

#[test]
fn propagates_a_height_overflow() {
    let overflow = "65536".parse::<u16>().unwrap_err();
    assert_eq!(dimensions("1", "65536"), Err(overflow));
}
