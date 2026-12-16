//! 15 · Keep recent events
//!
//! Start with [A, B]. Add C at the back and D at the front.
//! Predict who leaves when you serve the front and who remains in order.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-15
//!
//! Append event at the back of the queue. Keep at most limit events by
//! removing the oldest entries from the front. The limit can shrink between
//! calls. A limit of zero empties the queue.
//!
//! Adding "d" to ["a", "b", "c"] with limit 2 leaves ["c", "d"].
//!
//! https://doc.rust-lang.org/book/ch08-00-common-collections.html
//! https://doc.rust-lang.org/std/collections/struct.VecDeque.html

use std::collections::VecDeque;

pub fn record(events: &mut VecDeque<String>, event: String, limit: usize) {
    todo!()
}
