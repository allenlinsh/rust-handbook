//! 01 · Check for a free slot
//!
//! Predict what `fits(8, 8)` and `fits(9, 8)` return when `fits` uses `weight <= limit`.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-01
//!
//! Fix `has_room`. A worker accepts another job only when a slot is free.
//! `has_room(2, 3)` is true. At capacity, past capacity or with zero slots,
//! return false.
//!
//! https://doc.rust-lang.org/book/ch03-03-how-functions-work.html

pub fn has_room(busy: u32, slots: u32) -> bool {
    busy <= slots
}
