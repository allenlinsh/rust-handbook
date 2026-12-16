#[allow(unused_variables)]
#[path = "../exercises/ex24_run_report.rs"]
mod exercise;

use exercise::{summarize, Report};

#[test]
fn handles_no_logs_and_empty_logs() {
    assert_eq!(summarize(vec![]), Report::default());
    assert_eq!(summarize(vec![String::new()]), Report::default());
}

#[test]
fn counts_distinct_ids_across_logs() {
    let logs = vec!["PASS a\nFAIL b\nPASS a\n".into(), "FAIL b\nPASS c".into()];
    assert_eq!(
        summarize(logs),
        Report {
            passed: 2,
            failed: 1,
            conflicts: vec![]
        }
    );
}

#[test]
fn keeps_a_conflict_even_if_a_later_result_repeats() {
    let logs = vec!["FAIL x\nPASS x\nPASS x".into()];
    assert_eq!(
        summarize(logs),
        Report {
            passed: 0,
            failed: 0,
            conflicts: vec!["x".into()]
        }
    );
}

#[test]
fn reports_conflicts_in_sorted_order_for_any_log_order() {
    let a = String::from("PASS z\nFAIL a\nPASS t");
    let b = String::from("FAIL z\nPASS a\nFAIL v");
    let expected = Report {
        passed: 1,
        failed: 1,
        conflicts: vec!["a".into(), "z".into()],
    };
    assert_eq!(summarize(vec![a.clone(), b.clone()]), expected);
    assert_eq!(summarize(vec![b, a]), expected);
}
