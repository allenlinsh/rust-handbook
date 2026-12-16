//! Drain the channel before sorting. Arrival order can vary across workers.

use std::sync::mpsc::Receiver;

pub fn collect_messages(rx: Receiver<(usize, String)>) -> Vec<String> {
    let mut messages: Vec<_> = rx.into_iter().collect();
    messages.sort_by_key(|(sequence, _)| *sequence);
    messages.into_iter().map(|(_, text)| text).collect()
}
