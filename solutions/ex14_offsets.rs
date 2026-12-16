//! Filter before subtracting so every difference fits in an unsigned integer.

pub fn offsets(ticks: &[u32], origin: u32) -> Vec<u32> {
    ticks
        .iter()
        .copied()
        .filter(|&tick| tick >= origin)
        .map(|tick| tick - origin)
        .collect()
}
