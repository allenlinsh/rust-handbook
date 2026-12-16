//! 10 · Apply a text edit
//!
//! Predict the costs of Flat(3) and PerItem(3) for a basket with 4 items.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-10
//!
//! Match on edit and update the caller's String in place. Append adds one char.
//! Backspace removes the final char, if any. Clear empties the line.
//!
//! Applying Backspace to "café" leaves "caf".
//!
//! https://doc.rust-lang.org/book/ch06-02-match.html
//! https://doc.rust-lang.org/std/string/struct.String.html#method.pop

pub enum Edit {
    Append(char),
    Backspace,
    Clear,
}

pub fn apply(line: &mut String, edit: Edit) {
    match edit {
        Edit::Append(ch) => line.push(ch),
        Edit::Backspace => todo!(),
        Edit::Clear => todo!(),
    }
}
