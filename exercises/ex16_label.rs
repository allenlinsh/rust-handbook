//! 16 · Borrow a display label
//!
//! Predict whether you can print the result of `earlier("ant", &local)`
//! after the String local goes out of scope. It holds "zebra". The function
//! `fn earlier<'a>(a: &'a str, b: &'a str) -> &'a str` picks the first
//! word alphabetically.
//! Check your prediction: https://github.com/allenlinsh/rust-handbook/blob/main/warmups.md#exercise-16
//!
//! Return the trimmed title if it contains any non-whitespace characters.
//! Otherwise return fallback exactly as supplied, including its whitespace.
//! Borrow the result from the chosen input.
//!
//! label("  logs  ", "default") returns "logs".
//! label(" ", "default") returns "default".
//!
//! https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html

pub fn label<'a>(title: &'a str, fallback: &'a str) -> &'a str {
    todo!()
}
