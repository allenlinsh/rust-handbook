#[allow(unused_variables)]
#[path = "../exercises/ex08_byte_budget.rs"]
mod exercise;

use exercise::prefix;

#[test]
fn ascii_cut() {
    assert_eq!(prefix("ready", 3), "rea");
}

#[test]
fn inside_a_character() {
    assert_eq!(prefix("A猫B", 3), "A");
    assert_eq!(prefix("🦀!", 2), "");
}

#[test]
fn exact_boundary() {
    let text = String::from("café!");
    let cut = prefix(&text, 5);
    assert_eq!(cut, "café");
    assert_eq!(cut.as_ptr(), text.as_ptr());
}

#[test]
fn zero_and_oversized_budgets() {
    assert_eq!(prefix("ok", 0), "");
    assert_eq!(prefix("", 3), "");
    assert_eq!(prefix("ok", usize::MAX), "ok");
}
