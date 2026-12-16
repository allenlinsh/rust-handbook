//! The two input borrows overlap for 'a, so either can supply the returned slice.

pub fn label<'a>(title: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        fallback
    } else {
        trimmed
    }
}
