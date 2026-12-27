use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, BorderType, List},
};
use serde::{Deserialize, Deserializer, de::Error as _};

#[derive(Clone, Copy)]
pub struct Scene<S> {
    pub state: S,
    pub theme: Theme,
}

#[derive(Clone, Copy)]
pub struct Panel<'a> {
    pub title: &'a str,
    pub focused: bool,
}

pub struct Highlight<'a> {
    pub list: List<'a>,
    pub focused: bool,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    #[serde(deserialize_with = "_rgb")]
    pub foreground: Color,
    #[serde(deserialize_with = "_rgb")]
    pub accent: Color,
    #[serde(deserialize_with = "_rgb")]
    pub muted: Color,
    #[serde(deserialize_with = "_rgb")]
    pub success: Color,
    #[serde(deserialize_with = "_rgb")]
    pub warning: Color,
    #[serde(deserialize_with = "_rgb")]
    pub error: Color,
}

pub struct Region<S> {
    pub area: Rect,
    pub state: S,
    pub theme: Theme,
}

const PANEL_BORDER: BorderType = BorderType::Rounded;

const SELECTION_MARKER: &str = "› ";

const EMPHASIS: Style = Style::new().add_modifier(Modifier::BOLD);

impl Theme {
    pub(super) const PLAIN: Self = Self {
        foreground: Color::Reset,
        accent: Color::Reset,
        muted: Color::Reset,
        success: Color::Reset,
        warning: Color::Reset,
        error: Color::Reset,
    };

    #[must_use]
    pub const fn accent(self) -> Color {
        self.accent
    }

    #[must_use]
    pub const fn heading(self) -> Style {
        EMPHASIS.fg(self.accent)
    }

    #[must_use]
    pub const fn muted_style(self) -> Style {
        Style::new().fg(self.muted)
    }

    #[must_use]
    pub const fn message(self, error: bool) -> Style {
        if error {
            Style::new().fg(self.error)
        } else {
            self.muted_style()
        }
    }

    #[must_use]
    pub fn select(self, highlight: Highlight<'_>) -> List<'_> {
        let Highlight { list, focused } = highlight;
        list.highlight_symbol(Span::styled(
            SELECTION_MARKER,
            Style::new().fg(self._focus(focused)),
        ))
        .highlight_style(EMPHASIS)
    }

    #[must_use]
    pub fn panel(self, panel: Panel<'_>) -> Block<'_> {
        let Panel { title, focused } = panel;
        Block::bordered()
            .border_type(PANEL_BORDER)
            .border_style(Style::new().fg(self._focus(focused)))
            .title_style(self.heading())
            .title(title)
    }

    const fn _focus(self, focused: bool) -> Color {
        if focused { self.accent } else { self.muted }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::PLAIN
    }
}

fn _rgb<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Color, D::Error> {
    let color = String::deserialize(deserializer)?;
    let Some(hex) = color.strip_prefix('#') else {
        return Err(D::Error::custom("expected #RRGGBB"));
    };
    if hex.len() != 6
        || !hex.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(D::Error::custom("expected #RRGGBB"));
    }
    color.parse().map_err(D::Error::custom)
}
