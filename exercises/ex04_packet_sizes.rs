//! 04 · Split a payload
//!
//! Predict the box sizes after packing 6 books in boxes of 3. What if capacity is zero?
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-04
//!
//! Return packet sizes in order. Fill each packet before starting another.
//! `packet_sizes(10, 4)` returns `[4, 4, 2]`. Return an empty vector for
//! zero bytes or a zero limit. Handle the zero limit before entering a loop.
//!
//! https://doc.rust-lang.org/book/ch08-01-vectors.html

pub fn packet_sizes(bytes: u32, limit: u32) -> Vec<u32> {
    vec![bytes]
}
