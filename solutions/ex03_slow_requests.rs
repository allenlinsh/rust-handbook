//! Increment the counter once for each late request, even when two times match.

pub fn count_slow(times_ms: &[u32], budget_ms: u32) -> usize {
    let mut count = 0;
    for &time in times_ms {
        if time > budget_ms {
            count += 1;
        }
    }
    count
}
