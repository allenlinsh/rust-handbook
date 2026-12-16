//! Keep both observations per ID. A later repeat cannot erase a conflict.

use std::collections::HashMap;
use std::thread;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub passed: usize,
    pub failed: usize,
    pub conflicts: Vec<String>,
}

fn parse(log: String) -> Vec<(String, bool)> {
    log.lines()
        .map(|line| {
            let (outcome, id) = line.split_once(' ').unwrap();
            (id.to_owned(), outcome == "PASS")
        })
        .collect()
}

pub fn summarize(logs: Vec<String>) -> Report {
    let mut workers = Vec::new();
    for log in logs {
        workers.push(thread::spawn(move || parse(log)));
    }

    let mut seen = HashMap::new();
    for worker in workers {
        for (id, passed) in worker.join().unwrap() {
            let (saw_pass, saw_fail) = seen.entry(id).or_insert((false, false));
            if passed {
                *saw_pass = true;
            } else {
                *saw_fail = true;
            }
        }
    }

    let mut report = Report::default();
    for (id, (saw_pass, saw_fail)) in seen {
        if saw_pass && saw_fail {
            report.conflicts.push(id);
        } else if saw_pass {
            report.passed += 1;
        } else {
            report.failed += 1;
        }
    }
    report.conflicts.sort();
    report
}
