#[allow(unused_variables)]
#[path = "../exercises/ex16_label.rs"]
mod exercise;

use exercise::label;

#[test]
fn borrows_the_trimmed_region_of_the_original_title() {
    let title = String::from("  left  panel  ");
    let result = label(&title, "untitled");
    assert_eq!(result, "left  panel");
    assert!(std::ptr::eq(result, title.trim()));
}

#[test]
fn borrows_the_fallback_unchanged_for_whitespace() {
    let fallback = String::from(" daily ");
    let result = label("\t \n", &fallback);
    assert_eq!(result, " daily ");
    assert!(std::ptr::eq(result, fallback.as_str()));
}

#[test]
fn empty_title_uses_the_fallback() {
    assert_eq!(label("", "inbox"), "inbox");
}

#[test]
fn keeps_multibyte_text() {
    assert_eq!(label("　東京　", "city"), "東京");
}
