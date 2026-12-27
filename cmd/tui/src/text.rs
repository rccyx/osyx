use snafu::CleanedErrorText;
use std::error::Error;

#[must_use]
pub fn escape_control(text: &str) -> String {
    let mut output = String::new();
    for ch in text.chars() {
        if ch.is_control() {
            output.extend(ch.escape_default());
        } else {
            output.push(ch);
        }
    }
    output
}

// one line with every cause, so a failure deep in the stack stays visible
// on screen and on stderr
#[must_use]
pub fn error_chain(error: &dyn Error) -> String {
    CleanedErrorText::new(error)
        .map(|(_, text, _)| text)
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(": ")
}
