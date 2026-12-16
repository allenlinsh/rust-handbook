#[allow(unused_variables)]
#[path = "../exercises/ex07_clear_counters.rs"]
mod exercise;

use exercise::clear_errors;

#[test]
fn counts_entries_instead_of_errors() {
    let mut counters = [3, 0, 2];
    assert_eq!(clear_errors(&mut counters), 2);
    assert_eq!(counters, [0, 0, 0]);
}

#[test]
fn resets_only_the_slice() {
    let mut counters = [2, 9, 8, 4];
    clear_errors(&mut counters[1..3]);
    assert_eq!(counters, [2, 0, 0, 4]);
}

#[test]
fn second_reset_changes_nothing() {
    let mut counters = [u32::MAX, 1];
    clear_errors(&mut counters);
    assert_eq!(clear_errors(&mut counters), 0);
}

#[test]
fn empty_slice() {
    assert_eq!(clear_errors(&mut []), 0);
}
