//! Check the free space first so even the largest request cannot overflow the sum.

pub struct Buffer {
    pub used: usize,
    pub capacity: usize,
}

impl Buffer {
    pub fn reserve(&mut self, bytes: usize) -> bool {
        if bytes > self.capacity - self.used {
            return false;
        }
        self.used += bytes;
        true
    }
}
