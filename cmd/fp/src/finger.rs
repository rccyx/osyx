use std::fmt;

#[cfg(test)]
#[path = "../tests/unit/finger.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Hand {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Digit {
    Thumb,
    Index,
    Middle,
    Ring,
    Little,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Finger {
    pub hand: Hand,
    pub digit: Digit,
}

pub const FINGERS: [Finger; 10] = [
    Finger {
        hand: Hand::Left,
        digit: Digit::Little,
    },
    Finger {
        hand: Hand::Left,
        digit: Digit::Ring,
    },
    Finger {
        hand: Hand::Left,
        digit: Digit::Middle,
    },
    Finger {
        hand: Hand::Left,
        digit: Digit::Index,
    },
    Finger {
        hand: Hand::Left,
        digit: Digit::Thumb,
    },
    Finger {
        hand: Hand::Right,
        digit: Digit::Thumb,
    },
    Finger {
        hand: Hand::Right,
        digit: Digit::Index,
    },
    Finger {
        hand: Hand::Right,
        digit: Digit::Middle,
    },
    Finger {
        hand: Hand::Right,
        digit: Digit::Ring,
    },
    Finger {
        hand: Hand::Right,
        digit: Digit::Little,
    },
];

impl Finger {
    pub fn bus_name(self) -> String {
        let hand = match self.hand {
            Hand::Left => "left",
            Hand::Right => "right",
        };
        let digit = self.digit.label().to_ascii_lowercase();
        match self.digit {
            Digit::Thumb => format!("{hand}-{digit}"),
            _ => format!("{hand}-{digit}-finger"),
        }
    }

    pub fn from_bus(name: &str) -> Option<Self> {
        FINGERS.into_iter().find(|finger| finger.bus_name() == name)
    }
}

impl Digit {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Thumb => "Thumb",
            Self::Index => "Index",
            Self::Middle => "Middle",
            Self::Ring => "Ring",
            Self::Little => "Little",
        }
    }
}

impl fmt::Display for Finger {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hand = match self.hand {
            Hand::Left => "Left",
            Hand::Right => "Right",
        };
        write!(
            formatter,
            "{hand} {}",
            self.digit.label().to_ascii_lowercase()
        )
    }
}
