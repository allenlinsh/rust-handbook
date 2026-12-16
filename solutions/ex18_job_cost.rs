//! Each type sets its own price. The loop only needs the Cost method.

pub trait Cost {
    fn cost(&self) -> u64;
}

pub struct Job {
    pub units: u64,
    pub rate: u64,
}

impl Cost for Job {
    fn cost(&self) -> u64 {
        self.units * self.rate
    }
}

pub fn batch_cost<T: Cost>(jobs: &[T]) -> u64 {
    jobs.iter().map(|job| job.cost()).sum()
}
