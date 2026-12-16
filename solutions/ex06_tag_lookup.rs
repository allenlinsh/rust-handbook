//! Return as soon as a borrowed entry matches. Reaching the end means none matched.

pub fn has_tag(tags: &[String], target: &str) -> bool {
    for tag in tags {
        if tag == target {
            return true;
        }
    }
    false
}
