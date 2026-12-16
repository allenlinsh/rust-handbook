#[allow(unused_variables)]
#[path = "../exercises/ex13_worker_totals.rs"]
mod exercise;

use exercise::worker_totals;
use std::collections::HashMap;

#[test]
fn combines_interleaved_reports() {
    let records = [(1, 5), (4, 8), (1, 3), (1, 7), (4, 1)];
    assert_eq!(worker_totals(&records), HashMap::from([(1, 15), (4, 9)]));
}

#[test]
fn keeps_workers_that_report_zero() {
    assert_eq!(worker_totals(&[(5, 0)]), HashMap::from([(5, 0)]));
}

#[test]
fn totals_can_exceed_u32() {
    let totals = worker_totals(&[(2, u32::MAX), (2, 1)]);
    assert_eq!(totals[&2], 4_294_967_296);
}

#[test]
fn no_records_means_no_workers() {
    assert!(worker_totals(&[]).is_empty());
}
