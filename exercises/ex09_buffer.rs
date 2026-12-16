//! 09 · Reserve buffer space
//!
//! Predict the two totals if a cart has 3 items at 4 each and you call
//! add(2), total(), then total() again.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-09
//!
//! Implement Buffer::reserve. If the bytes fit, increase used and return true.
//! Otherwise return false and leave the buffer unchanged. Assume used <= capacity.
//! Even a request for usize::MAX bytes must be safe to check.
//!
//! With 6 of 10 bytes used, reserving 5 fails. Reserving 4 then fills the buffer.
//!
//! https://doc.rust-lang.org/book/ch05-03-method-syntax.html

pub struct Buffer {
    pub used: usize,
    pub capacity: usize,
}

impl Buffer {
    pub fn reserve(&mut self, bytes: usize) -> bool {
        todo!()
    }
}
