//! 17 · Order two values
//!
//! Predict the smaller integer in (12, 9) and the earlier string in ("12", "9").
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-17
//!
//! Add the Ord bound to T. Return both inputs in ascending order.
//! Move them into the tuple so the caller can use types without Clone.
//! For example, ordered_pair(7, 2) returns (2, 7).
//!
//! https://doc.rust-lang.org/book/ch10-02-traits.html#trait-bound-syntax

pub fn ordered_pair<T>(left: T, right: T) -> (T, T) {
    todo!()
}
