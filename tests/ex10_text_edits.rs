#[path = "../exercises/ex10_text_edits.rs"]
mod exercise;

use exercise::{apply, Edit};

#[test]
fn appends_to_the_existing_line() {
    let mut line = String::from("go");
    apply(&mut line, Edit::Append('!'));
    assert_eq!(line, "go!");
}

#[test]
fn backspace_removes_one_character() {
    let mut line = String::from("a界");
    apply(&mut line, Edit::Backspace);
    assert_eq!(line, "a");
}

#[test]
fn backspace_on_an_empty_line_is_harmless() {
    let mut line = String::new();
    apply(&mut line, Edit::Backspace);
    assert!(line.is_empty());
}

#[test]
fn clear_discards_every_prior_edit() {
    let mut line = String::from("draft");
    apply(&mut line, Edit::Append('?'));
    apply(&mut line, Edit::Clear);
    assert!(line.is_empty());
    apply(&mut line, Edit::Append('x'));
    assert_eq!(line, "x");
}
