#[allow(unused_variables)]
#[path = "../exercises/ex05_handoff.rs"]
mod exercise;

use exercise::handoff;

#[test]
fn pending_jobs_stay_first() {
    let result = handoff(vec!["x".into()], vec!["b".into(), "a".into()]);
    assert_eq!(result, ["x", "b", "a"]);
}

#[test]
fn duplicates_are_jobs() {
    assert_eq!(handoff(vec!["a".into()], vec!["a".into()]), ["a", "a"]);
}

#[test]
fn nothing_pending() {
    assert_eq!(handoff(vec![], vec!["x".into()]), ["x"]);
}

#[test]
fn no_arrivals() {
    assert_eq!(handoff(vec!["x".into()], vec![]), ["x"]);
}
