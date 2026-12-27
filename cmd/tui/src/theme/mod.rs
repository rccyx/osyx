use std::{cell::RefCell, env};

use crate::Error;
use file::ThemeFile;

pub use style::{Highlight, Panel, Region, Scene, Theme};

mod file;
mod style;

thread_local! {
    static FILE: RefCell<Option<ThemeFile>> = const { RefCell::new(None) };
}

pub fn current() -> Result<Theme, Error> {
    if env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty())
    {
        return Ok(Theme::PLAIN);
    }
    FILE.with_borrow_mut(|slot| {
        let file = match slot {
            Some(file) => file,
            None => slot.insert(ThemeFile::open()?),
        };
        file.current()
    })
}
