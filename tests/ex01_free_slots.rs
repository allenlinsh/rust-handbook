#[allow(unused_variables)]
#[path = "../exercises/ex01_free_slots.rs"]
mod exercise;

use exercise::has_room;

#[test]
fn one_remaining_slot() {
    assert!(has_room(2, 3));
}

#[test]
fn full_worker() {
    assert!(!has_room(3, 3), "All three slots are occupied.");
}

#[test]
fn overcommitted_worker() {
    assert!(!has_room(5, 3));
}

#[test]
fn zero_slots() {
    assert!(
        !has_room(0, 0),
        "A worker with no slots cannot accept a job."
    );
}
