use crate::delay::Delay;

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Wheel {
    Hours,
    Minutes,
    Seconds,
}

#[derive(Clone, Copy)]
pub struct Turn {
    pub delay: Delay,
    pub offset: i32,
}

#[derive(Clone, Copy)]
pub struct Selection {
    pub delay: Delay,
    pub number: i32,
}

impl Wheel {
    pub const ALL: [Self; 3] =
        [Self::Hours, Self::Minutes, Self::Seconds];

    pub const fn left(self) -> Self {
        match self {
            Self::Hours | Self::Minutes => Self::Hours,
            Self::Seconds => Self::Minutes,
        }
    }

    pub const fn right(self) -> Self {
        match self {
            Self::Hours => Self::Minutes,
            Self::Minutes | Self::Seconds => Self::Seconds,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Hours => "HOURS",
            Self::Minutes => "MINUTES",
            Self::Seconds => "SECONDS",
        }
    }

    fn _number(self, delay: Delay) -> i32 {
        i32::try_from(delay.seconds())
            .unwrap_or_default()
            .checked_div(self._seconds())
            .unwrap_or_default()
            .rem_euclid(self._count())
    }

    pub fn at_offset(self, turn: Turn) -> i32 {
        self._number(turn.delay)
            .saturating_add(turn.offset)
            .rem_euclid(self._count())
    }

    pub fn spin(self, turn: Turn) -> Delay {
        let delta = self
            .at_offset(turn)
            .saturating_sub(self._number(turn.delay))
            .saturating_mul(self._seconds());
        Delay::from_seconds(
            turn.delay.seconds().saturating_add_signed(delta),
        )
    }

    pub fn select(self, selection: Selection) -> Delay {
        let number = if selection.number < self._count() {
            selection.number
        } else {
            selection.number % 10
        };
        self.spin(Turn {
            delay: selection.delay,
            offset: number
                .saturating_sub(self._number(selection.delay)),
        })
    }

    const fn _count(self) -> i32 {
        match self {
            Self::Hours => 24,
            Self::Minutes | Self::Seconds => 60,
        }
    }

    const fn _seconds(self) -> i32 {
        match self {
            Self::Hours => 3_600,
            Self::Minutes => 60,
            Self::Seconds => 1,
        }
    }
}
