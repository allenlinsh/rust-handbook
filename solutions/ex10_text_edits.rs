//! String::pop removes one Unicode scalar value and leaves an empty string alone.

pub enum Edit {
    Append(char),
    Backspace,
    Clear,
}

pub fn apply(line: &mut String, edit: Edit) {
    match edit {
        Edit::Append(ch) => line.push(ch),
        Edit::Backspace => {
            line.pop();
        }
        Edit::Clear => line.clear(),
    }
}
