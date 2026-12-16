//! 08 · Fit text into a byte budget
//!
//! Predict the longest complete prefix of `"aéb"` for budgets of 2 and 3 bytes.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-08
//!
//! Return the longest borrowed prefix of `text` that fits in `budget` bytes.
//! Keep UTF-8 valid. A large budget returns the full text. A zero budget
//! returns `""`. For example, `prefix("café", 4)` returns `"caf"`.
//!
//! https://doc.rust-lang.org/std/primitive.str.html#method.is_char_boundary

pub fn prefix(text: &str, budget: usize) -> &str {
    todo!()
}
