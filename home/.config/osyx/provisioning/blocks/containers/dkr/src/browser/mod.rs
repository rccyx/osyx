use self::{state::Browser, stream::Viewer, work::Work};
use crate::engine::{
    CopyRequest, Engine, Lifecycle, Plan, Project, Resource, Watch,
};
use error::EventSnafu;
use ratatui::crossterm::event::{Event, KeyEventKind};
use snafu::ResultExt;
use std::time::Duration;
use tui::{Input, Session};

pub use error::Error;

mod dialog;
mod dispatch;
mod error;
mod events;
mod state;
mod stream;
mod view;
mod work;

enum Action {
    Quit,
    Refresh,
    Shell(ShellTarget),
    ComposePreview,
    Compose(Project),
    Inspect(Resource),
    Lifecycle {
        resource: Resource,
        action: Lifecycle,
    },
    Copy(CopyRequest),
    Remove(Plan),
}

struct ShellTarget {
    resource: Resource,
    start: bool,
}

enum Modal {
    Query,
    Wipe,
    Input(Field),
    Review(Review),
    View(Viewer),
}

struct Field {
    intent: FieldIntent,
    text: String,
}

enum FieldIntent {
    Source(Resource),
    Destination { container: Resource, source: String },
}

struct Review {
    viewer: Viewer,
    action: Action,
    confirmation: Option<String>,
}

struct Console<'a> {
    engine: &'a Engine,
    session: &'a mut Session,
    watch: &'a mut Watch,
    browser: &'a mut Browser,
}

const POLL: Duration = Duration::from_millis(40);

pub async fn run(engine: Engine) -> Result<(), Error> {
    let mut session = Session::open(Input::Paste)?;
    let mut watch = Watch::start(engine.clone());
    let mut browser = Browser::default();
    let console = Console {
        engine: &engine,
        session: &mut session,
        watch: &mut watch,
        browser: &mut browser,
    };
    let outcome = _run(console).await;
    drop(session);
    // quitting waits for running work, so its failure still surfaces
    if let Some(work) = browser.work.take() {
        work.wait().await?;
    }
    outcome
}

impl Console<'_> {
    async fn _refresh(&mut self) -> bool {
        let mut redraw = self.browser.absorb(&mut self.watch.updates);
        redraw |= self._work().await;
        if let Some(Modal::View(viewer)) = &mut self.browser.modal {
            redraw |= viewer.tick();
        }
        redraw
    }

    fn _draw(&mut self) -> Result<(), Error> {
        let browser = &mut *self.browser;
        let endpoint = self.engine.endpoint();
        self.session.draw(|frame, theme| {
            view::draw(
                frame,
                view::ConsoleView {
                    browser,
                    theme,
                    endpoint,
                },
            );
        })?;
        Ok(())
    }

    fn _input(
        &mut self,
        event: Event,
    ) -> Result<Option<Action>, Error> {
        match event {
            Event::Key(key) => {
                let input = events::BrowserInput {
                    engine: self.engine,
                    key,
                };
                events::handle(self.browser, input)
            }
            Event::Paste(text) => {
                dialog::paste(self.browser, &text);
                Ok(None)
            }
            _ => Ok(None),
        }
    }

    fn _notice(&mut self, error: &Error) {
        self.browser.notice = tui::error_chain(error);
    }

    fn _apply(&mut self, action: Action) {
        if !matches!(action, Action::Refresh)
            && let Err(error) = self.dispatch(action)
        {
            let text = tui::error_chain(&error);
            let viewer = Viewer::text("Error", &text);
            self.browser.modal = Some(Modal::View(viewer));
        }
        self.watch.refresh();
    }

    async fn _work(&mut self) -> bool {
        let Some(work) =
            self.browser.work.take_if(|work| work.is_finished())
        else {
            return false;
        };
        let title = work.title;
        let result = work.wait().await;
        self.browser.modal = Some(work::finish(title, result));
        self.watch.refresh();
        true
    }
}

impl Review {
    const fn new(viewer: Viewer, action: Action) -> Self {
        let confirmation = match &action {
            Action::Remove(plan) if plan.wipe() => {
                Some(String::new())
            }
            _ => None,
        };
        Self {
            viewer,
            action,
            confirmation,
        }
    }
}

async fn _run(mut console: Console<'_>) -> Result<(), Error> {
    let mut redraw = true;
    loop {
        redraw |= console._refresh().await;
        if redraw {
            console._draw()?;
            redraw = false;
        }
        let Some(event) =
            tui::poll_event(POLL).context(EventSnafu)?
        else {
            continue;
        };
        if _ignored(&event) {
            continue;
        }
        redraw = true;
        match console._input(event) {
            Ok(Some(Action::Quit)) => return Ok(()),
            Ok(Some(action)) => console._apply(action),
            Ok(None) => (),
            Err(error) => console._notice(&error),
        }
    }
}

// key releases and focus or mouse events change nothing on screen
const fn _ignored(event: &Event) -> bool {
    match event {
        Event::Resize(..) | Event::Paste(_) => false,
        Event::Key(key) => matches!(key.kind, KeyEventKind::Release),
        _ => true,
    }
}
