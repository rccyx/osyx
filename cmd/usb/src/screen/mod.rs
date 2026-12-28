mod error;
mod input;
mod state;
mod view;
mod work;

use crate::{browser, storage::permission};
use error::PollSnafu;
use snafu::ResultExt;
use state::{Effect, Operation, State};
use std::time::{Duration, Instant};
use work::Work;

pub use error::Error;

const REFRESH: Duration = Duration::from_secs(2);

pub async fn run(icons: bool) -> Result<(), Error> {
    let mut terminal = tui::Session::open(tui::Input::Keys)?;
    let mut state = State::new(icons);
    let mut work = Work::default();
    let mut refresh = Instant::now();
    loop {
        if let Some(mount) = work.collect(&mut state).await {
            state.message =
                match terminal.suspend(|| browser::run(&mount)) {
                    Ok(()) => "File browser closed".into(),
                    Err(error) => tui::error_chain(&error),
                };
            refresh = Instant::now();
        }
        if refresh <= Instant::now() && work.snapshot.is_none() {
            work.refresh();
            refresh = Instant::now()
                .checked_add(REFRESH)
                .unwrap_or_else(Instant::now);
        }
        terminal.draw(|frame, theme| {
            view::draw(
                frame,
                tui::Scene {
                    state: &mut state,
                    theme,
                },
            );
        })?;
        let effect = tui::poll_press(Duration::from_millis(50))
            .context(PollSnafu)?
            .map_or(Effect::None, |key| input::key(&mut state, key));
        match effect {
            Effect::Quit => return Ok(()),
            Effect::Run(request) => {
                match _allow(&mut terminal, &request.operation) {
                    Ok(()) => state.begin(work.start(*request)),
                    Err(error) => state.fail(&error),
                }
            }
            Effect::Cancel => work.cancel(&mut state),
            Effect::None => (),
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

fn _allow(
    terminal: &mut tui::Session,
    operation: &Operation,
) -> Result<(), Error> {
    if !operation.needs_password() {
        return Ok(());
    }
    terminal.suspend(|| permission::ask().map_err(Error::from))
}
