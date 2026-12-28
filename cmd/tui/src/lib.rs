pub use error::Error;
pub use input::{append_paste, is_interrupt, poll_event, poll_press};
pub use selection::{Marks, Movement, navigate};
pub use session::Session;
pub use terminal::Input;
pub use text::{error_chain, escape_control};
pub use text_box::TextBox;
pub use theme::{Highlight, Panel, Region, Scene, Theme};

mod error;
#[cfg(feature = "graphics")]
pub mod graphics;
mod input;
mod selection;
mod session;
mod terminal;
mod text;
mod text_box;
mod theme;

pub struct FrameArea<'a, 'frame> {
    pub frame: &'a mut ratatui::Frame<'frame>,
    pub area: ratatui::layout::Rect,
}
