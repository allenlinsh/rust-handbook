//! 22 · Collect worker messages
//!
//! Predict the receive order if the only sender queues 8 then 3 and is
//! dropped before reading begins.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-22
//!
//! Read (sequence, text) messages until all senders are gone.
//! Return only the texts, ordered by increasing sequence number.
//! Numbers are unique and can have gaps. Keep repeated texts.
//! For example, (9, "done"), (2, "start") gives ["start", "done"].
//!
//! https://doc.rust-lang.org/book/ch16-02-message-passing.html

use std::sync::mpsc::Receiver;

pub fn collect_messages(rx: Receiver<(usize, String)>) -> Vec<String> {
    todo!()
}
