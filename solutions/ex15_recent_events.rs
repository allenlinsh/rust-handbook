//! Keep removing from the front until the queue fits the current limit.

use std::collections::VecDeque;

pub fn record(events: &mut VecDeque<String>, event: String, limit: usize) {
    events.push_back(event);
    while events.len() > limit {
        events.pop_front();
    }
}
