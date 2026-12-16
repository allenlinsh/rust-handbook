//! A comparison borrows its operands. Both values can still move into the result.

pub fn ordered_pair<T: Ord>(left: T, right: T) -> (T, T) {
    if left <= right {
        (left, right)
    } else {
        (right, left)
    }
}
