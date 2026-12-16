//! 18 · Price a batch
//!
//! Predict the combined area of two rectangles measuring 2 by 5 and 3 by 4.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-18
//!
//! A job costs units times rate, in cents. Implement Cost for Job and
//! sum the cost of any slice whose elements implement Cost. An empty
//! batch costs zero. Assume all products and totals fit in u64.
//! For example, 3 units at 5 cents and 1 at 8 cost 23 cents.
//!
//! https://doc.rust-lang.org/book/ch10-02-traits.html#implementing-a-trait-on-a-type

pub trait Cost {
    fn cost(&self) -> u64;
}

pub struct Job {
    pub units: u64,
    pub rate: u64,
}

impl Cost for Job {
    fn cost(&self) -> u64 {
        todo!()
    }
}

pub fn batch_cost<T: Cost>(jobs: &[T]) -> u64 {
    todo!()
}
