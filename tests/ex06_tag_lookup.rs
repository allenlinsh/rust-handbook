#[allow(unused_variables)]
#[path = "../exercises/ex06_tag_lookup.rs"]
mod exercise;

use exercise::has_tag;

#[test]
fn matches_late_entry() {
    let tags = vec!["dev".into(), "gpu".into()];
    assert!(has_tag(&tags, "gpu"));
    assert_eq!(tags, ["dev", "gpu"]);
}

#[test]
fn partial_tag_is_different() {
    assert!(!has_tag(&["gpu0".into()], "gpu"));
}

#[test]
fn case_and_spaces_matter() {
    assert!(!has_tag(&["GPU".into(), "gpu ".into()], "gpu"));
}

#[test]
fn empty_tag_requires_an_entry() {
    assert!(!has_tag(&[], ""));
    assert!(has_tag(&[String::new()], ""));
}
