// what the person at the reader should do next. the token is how the
// root child streams it back to the TUI
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Prompt {
    Place,
    Swipe,
    Scan,
    Accepted,
    SwipeFull,
    Center,
    Lift,
    Slower,
    Retry,
}

impl Prompt {
    pub const fn text(self) -> &'static str {
        match self {
            Self::Place => "Place your finger on the reader.",
            Self::Swipe => "Swipe your finger across the reader.",
            Self::Scan => "Scan your finger.",
            Self::Accepted => {
                "Scan accepted. Lift your finger and scan again."
            }
            Self::SwipeFull => {
                "Swipe across the full sensor and try again."
            }
            Self::Center => "Center your finger and try again.",
            Self::Lift => "Remove your finger, then try again.",
            Self::Slower => "Scan more slowly and try again.",
            Self::Retry => "Try scanning again.",
        }
    }

    pub const fn token(self) -> &'static str {
        match self {
            Self::Place => "place",
            Self::Swipe => "swipe",
            Self::Scan => "scan",
            Self::Accepted => "accepted",
            Self::SwipeFull => "swipe-full",
            Self::Center => "center",
            Self::Lift => "lift",
            Self::Slower => "slower",
            Self::Retry => "retry",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "place" => Some(Self::Place),
            "swipe" => Some(Self::Swipe),
            "scan" => Some(Self::Scan),
            "accepted" => Some(Self::Accepted),
            "swipe-full" => Some(Self::SwipeFull),
            "center" => Some(Self::Center),
            "lift" => Some(Self::Lift),
            "slower" => Some(Self::Slower),
            "retry" => Some(Self::Retry),
            _ => None,
        }
    }
}
