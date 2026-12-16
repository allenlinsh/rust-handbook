//! Check the pause first. The smaller of the two counts bounds a running batch.

pub fn batch_size(waiting: u32, limit: u32, paused: bool) -> u32 {
    if paused {
        0
    } else {
        waiting.min(limit)
    }
}
