use crate::transfer::Operation;
use error::{HomeSnafu, PollSnafu, RemovalSnafu};
use snafu::{OptionExt, ResultExt, ensure};
use std::{env, path::PathBuf, time::Duration};
use tui::{Input, Scene, Session};

pub use error::Error;

mod error;
mod events;
mod pane;
mod scan;
mod state;
mod view;
mod worker;

pub struct Start {
    pub operation: Operation,
    pub source: PathBuf,
    pub destination: Option<PathBuf>,
}

const KEY_WAIT: Duration = Duration::from_millis(50);

pub fn run(start: Start) -> Result<(), Error> {
    let mut panes = vec![pane::Pane::open(&start.source, false)?];
    let removing = start.operation == Operation::Remove;
    ensure!(!removing || start.destination.is_none(), RemovalSnafu);
    if !removing {
        let destination = start
            .destination
            .or_else(|| env::var_os("HOME").map(PathBuf::from))
            .context(HomeSnafu)?;
        panes.push(pane::Pane::open(&destination, true)?);
    }
    let mut state = state::State {
        operation: start.operation,
        panes,
        active: 0,
        marked: tui::Marks::default(),
        target: None,
        review: None,
        task: None,
        progress: None,
        help: false,
        message: String::new(),
        error: false,
    };
    let mut session = Session::open(Input::Keys)?;
    loop {
        state.tick();
        session.draw(|frame, theme| {
            view::draw(
                frame,
                Scene {
                    state: &mut state,
                    theme,
                },
            );
        })?;
        let Some(key) =
            tui::poll_press(KEY_WAIT).context(PollSnafu)?
        else {
            continue;
        };
        // a failed key action is shown on screen and the session
        // keeps going
        match events::handle(&mut state, key) {
            Ok(true) => return Ok(()),
            Ok(false) => {}
            Err(error) => state.fail(&error),
        }
    }
}
