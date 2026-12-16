//! Iterating by value moves each String into the destination.

pub fn handoff(mut pending: Vec<String>, incoming: Vec<String>) -> Vec<String> {
    for job in incoming {
        pending.push(job);
    }
    pending
}
