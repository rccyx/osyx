use error::{RangeSnafu, SyntaxSnafu};
use snafu::{OptionExt, ensure};
use std::str::FromStr;

pub use error::Error;

mod error;
#[cfg(test)]
#[path = "../../tests/unit/delay.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Delay(u32);

struct Number<'a> {
    value: u32,
    rest: &'a str,
}

const SECONDS_PER_MINUTE: u32 = 60;
const DAY: u32 = 86_400;

impl Delay {
    pub const fn from_seconds(seconds: u32) -> Self {
        if seconds < DAY {
            Self(seconds)
        } else {
            Self(DAY.saturating_sub(1))
        }
    }

    pub const fn seconds(self) -> u32 {
        self.0
    }

    fn _from_minutes(minutes: u32) -> Result<Self, Error> {
        let seconds = minutes
            .checked_mul(SECONDS_PER_MINUTE)
            .context(RangeSnafu)?;
        ensure!(seconds < DAY, RangeSnafu);
        Ok(Self(seconds))
    }
}

impl FromStr for Delay {
    type Err = Error;

    // accepts 45m, 8h and 8h45m, with minutes allowed past 59
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let hours = _number(text)?;
        if hours.rest == "m" {
            return Self::_from_minutes(hours.value);
        }
        let tail =
            hours.rest.strip_prefix('h').context(SyntaxSnafu)?;
        let minutes =
            hours.value.checked_mul(60).context(RangeSnafu)?;
        if tail.is_empty() {
            return Self::_from_minutes(minutes);
        }
        let extra = _number(tail)?;
        ensure!(extra.rest == "m", SyntaxSnafu);
        let total =
            minutes.checked_add(extra.value).context(RangeSnafu)?;
        Self::_from_minutes(total)
    }
}

// a digit run too long for u32 is out of range, not malformed
fn _number(text: &str) -> Result<Number<'_>, Error> {
    let split = text.bytes().take_while(u8::is_ascii_digit).count();
    let (digits, rest) = text.split_at(split);
    ensure!(!digits.is_empty(), SyntaxSnafu);
    let value = digits.parse().ok().context(RangeSnafu)?;
    Ok(Number { value, rest })
}
