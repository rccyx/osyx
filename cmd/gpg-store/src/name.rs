use snafu::{Snafu, ensure};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name(String);

#[derive(Debug, Snafu)]
#[snafu(display(
    concat!(
        "invalid name {:?}: use 1-128 ASCII letters, digits, ",
        "_, . or -, starting with a letter or digit",
    ),
    value
))]
pub struct Invalid {
    value: String,
}

const MAX_LENGTH: usize = 128;

impl Name {
    pub fn parse(value: &str) -> Result<Self, Invalid> {
        ensure!(_valid(value.as_bytes()), InvalidSnafu { value });
        Ok(Self(value.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Name {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

fn _valid(bytes: &[u8]) -> bool {
    (1..=MAX_LENGTH).contains(&bytes.len())
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.iter().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(*byte, b'_' | b'.' | b'-')
        })
}
