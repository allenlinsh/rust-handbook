#[allow(unused_variables)]
#[path = "../exercises/ex15_recent_events.rs"]
mod exercise;

use exercise::record;
use std::collections::VecDeque;

#[test]
fn appends_in_arrival_order() {
    let mut events = VecDeque::new();
    record(&mut events, "start".into(), 2);
    record(&mut events, "end".into(), 2);
    assert_eq!(events, ["start", "end"]);
}

#[test]
fn drops_the_oldest_and_keeps_duplicates() {
    let mut events = VecDeque::from(["a".into(), "b".into()]);
    record(&mut events, "b".into(), 2);
    assert_eq!(events, ["b", "b"]);
}

#[test]
fn a_smaller_limit_can_evict_several_events() {
    let mut events = VecDeque::from(["a".into(), "b".into(), "c".into()]);
    record(&mut events, "d".into(), 1);
    assert_eq!(events, ["d"]);
}

#[test]
fn zero_capacity_discards_even_the_new_event() {
    let mut events = VecDeque::from(["old".into()]);
    record(&mut events, "new".into(), 0);
    assert!(events.is_empty());
}
