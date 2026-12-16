//! Count writes to nonzero entries so a second call reports no changes.

pub fn clear_errors(counters: &mut [u32]) -> usize {
    let mut changed = 0;
    for counter in counters {
        if *counter != 0 {
            *counter = 0;
            changed += 1;
        }
    }
    changed
}
