#[allow(unused_variables)]
#[path = "../exercises/ex17_ordered_pairs.rs"]
mod exercise;

use exercise::ordered_pair;

#[test]
fn swaps_descending_integers() {
    assert_eq!(ordered_pair(3, -2), (-2, 3));
}

#[test]
fn keeps_ordered_text() {
    assert_eq!(ordered_pair("12", "9"), ("12", "9"));
}

#[test]
fn returns_both_equal_values() {
    assert_eq!(ordered_pair(5, 5), (5, 5));
}

#[test]
fn accepts_an_ordered_type_without_clone() {
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    struct Ticket(u32);

    assert_eq!(ordered_pair(Ticket(8), Ticket(3)), (Ticket(3), Ticket(8)));
}
