use crate::error::{
    DrawSnafu, Error, NotTerminalSnafu, PrepareSnafu, RestoreSnafu,
    SuspendedSnafu, TtySnafu,
};
use ratatui::{
    Frame, Terminal as Surface,
    backend::CrosstermBackend,
    crossterm::{
        event::{
            DisableBracketedPaste, DisableMouseCapture,
            EnableBracketedPaste, EnableMouseCapture,
        },
        execute,
        terminal::{
            EnterAlternateScreen, LeaveAlternateScreen,
            disable_raw_mode, enable_raw_mode,
        },
    },
};
use snafu::{ResultExt, ensure};
use std::{
    fs::File,
    io::{self, IsTerminal, Write},
    sync::Once,
};

#[derive(Clone, Copy)]
pub enum Input {
    Keys,
    Paste,
    Mouse,
}

#[derive(Clone, Copy)]
pub enum Output {
    Stdio,
    Tty,
}

pub struct Terminal {
    _surface: Surface<CrosstermBackend<Box<dyn Write + Send>>>,
    _input: Input,
    _active: bool,
}

static RESTORE_HOOK: Once = Once::new();

fn _restore(writer: &mut impl Write, input: Input) -> io::Result<()> {
    let paste = if matches!(input, Input::Paste | Input::Mouse) {
        execute!(writer, DisableBracketedPaste)
    } else {
        Ok(())
    };
    let mouse = if matches!(input, Input::Mouse) {
        execute!(writer, DisableMouseCapture)
    } else {
        Ok(())
    };
    let raw = disable_raw_mode();
    let screen = execute!(writer, LeaveAlternateScreen);
    paste.and(mouse).and(raw).and(screen)
}

// a panic leaves no caller to report a failed restore to
fn _restore_on_panic(input: Input, output: Output) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _restored = output
            ._writer()
            .map(|mut writer| _restore(&mut writer, input));
        previous(info);
    }));
}

impl Terminal {
    pub fn open(input: Input, output: Output) -> Result<Self, Error> {
        let writer = output._writer()?;
        RESTORE_HOOK.call_once(|| _restore_on_panic(input, output));
        let mut terminal = Self {
            _surface: Surface::new(CrosstermBackend::new(writer))
                .context(PrepareSnafu)?,
            _input: input,
            _active: false,
        };
        terminal._activate().context(PrepareSnafu)?;
        Ok(terminal)
    }

    pub fn draw(
        &mut self,
        render: impl FnOnce(&mut Frame<'_>),
    ) -> Result<(), Error> {
        ensure!(self._active, SuspendedSnafu);
        self._surface.draw(render).context(DrawSnafu)?;
        Ok(())
    }

    // a terminal that can't come back is fatal for the whole session,
    // so it outranks the operation's own failure
    pub fn suspend<T, E: From<Error>>(
        &mut self,
        operation: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        self._surface.show_cursor().context(RestoreSnafu)?;
        self._deactivate().context(RestoreSnafu)?;
        let outcome = operation();
        self._activate().context(PrepareSnafu)?;
        self._surface.clear().context(DrawSnafu)?;
        outcome
    }

    fn _activate(&mut self) -> io::Result<()> {
        enable_raw_mode()?;
        self._active = true;
        let writer = self._surface.backend_mut();
        execute!(writer, EnterAlternateScreen)?;
        if matches!(self._input, Input::Paste | Input::Mouse) {
            execute!(writer, EnableBracketedPaste)?;
        }
        if matches!(self._input, Input::Mouse) {
            execute!(writer, EnableMouseCapture)?;
        }
        Ok(())
    }

    fn _deactivate(&mut self) -> io::Result<()> {
        if self._active {
            _restore(self._surface.backend_mut(), self._input)?;
            self._active = false;
        }
        Ok(())
    }
}

impl Drop for Terminal {
    // drop has no caller to report a failed restore to
    fn drop(&mut self) {
        if self._active {
            let _shown = self._surface.show_cursor();
        }
        let _deactivated = self._deactivate();
    }
}

impl Output {
    fn _writer(self) -> Result<Box<dyn Write + Send>, Error> {
        match self {
            Self::Stdio => {
                ensure!(
                    io::stdin().is_terminal()
                        && io::stdout().is_terminal(),
                    NotTerminalSnafu
                );
                Ok(Box::new(io::stdout()))
            }
            Self::Tty => Ok(Box::new(
                File::options()
                    .read(true)
                    .write(true)
                    .open("/dev/tty")
                    .context(TtySnafu)?,
            )),
        }
    }
}
