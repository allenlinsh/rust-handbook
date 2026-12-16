//! 06 · Look up a tag
//!
//! Predict the counts of `"A1"` in `&row[1..]` and then `&row` for `["A1", "B2"]`.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-06
//!
//! Return true when the list contains the exact tag. Keep case and spaces
//! significant. A prefix does not count. For example, `["dev", "gpu"]`
//! contains `"gpu"` and misses `"gp"`. Search without copying the strings.
//!
//! https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html

pub fn has_tag(tags: &[String], target: &str) -> bool {
    todo!()
}
