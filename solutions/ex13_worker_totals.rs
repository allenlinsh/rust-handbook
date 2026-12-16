//! The entry holds a running total across all records for one worker.

use std::collections::HashMap;

pub fn worker_totals(records: &[(u16, u32)]) -> HashMap<u16, u64> {
    let mut totals = HashMap::new();
    for &(worker, bytes) in records {
        *totals.entry(worker).or_insert(0) += u64::from(bytes);
    }
    totals
}
