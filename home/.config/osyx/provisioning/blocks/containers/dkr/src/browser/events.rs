use super::{
    Action, Browser, Field, FieldIntent, Modal, Review, ShellTarget,
    Viewer,
    dialog::{self, plan, scope, show},
    error::{ContainersOnlySnafu, Error, ShellUnavailableSnafu},
};
use crate::engine::{
    Engine, Kind, Lifecycle, Plan, Resource, Scope, State,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use snafu::ensure;

#[derive(Clone, Copy)]
pub struct BrowserInput<'a, K> {
    pub engine: &'a Engine,
    pub key: K,
}

struct LifecycleTarget {
    row: Resource,
    action: Lifecycle,
}

const HELP: &str = "\
Tab  switch view
/    filter by name, ID or details
Space  mark or unmark
Enter  shell or inspect
i    inspect
l    follow marked container logs
t    live container process list
s    start container / sort images by size
x    stop container
R    restart container
c    copy out
Delete  review removal
C    clean resources older than 24h
W    wipe selected resource types
U    update Compose in the current directory
r    refresh inventory
q    quit

Esc closes a view. PgUp/PgDn scroll. End follows logs.";

pub(super) fn handle(
    browser: &mut Browser,
    input: BrowserInput<'_, KeyEvent>,
) -> Result<Option<Action>, Error> {
    let BrowserInput { engine, key } = input;
    // running work owns the console until it finishes
    if tui::is_interrupt(key) {
        return Ok(browser.work.is_none().then_some(Action::Quit));
    }
    if browser.work.is_some() {
        return Ok(None);
    }
    if let Some(modal) = browser.modal.take() {
        let input = dialog::DialogInput {
            modal,
            key: key.code,
        };
        return dialog::handle(browser, input);
    }
    browser.notice.clear();
    let input = BrowserInput {
        engine,
        key: key.code,
    };
    _browse(browser, input)
}

fn _browse(
    browser: &mut Browser,
    input: BrowserInput<'_, KeyCode>,
) -> Result<Option<Action>, Error> {
    let action = match input.key {
        KeyCode::Esc | KeyCode::Char('q') => Some(Action::Quit),
        KeyCode::Char('r') => Some(Action::Refresh),
        KeyCode::Char('i') => {
            Some(Action::Inspect(browser.choose()?.clone()))
        }
        KeyCode::Enter => return _open(browser),
        KeyCode::Delete if browser.kind != Kind::Network => {
            plan(browser, Plan::selected(browser.targets()?)?)
        }
        KeyCode::Char('C') => scope(browser, Scope::Clean)?,
        KeyCode::Char('W') => show(browser, Modal::Wipe),
        KeyCode::Char('U') => Some(Action::ComposePreview),
        KeyCode::Char('l' | 't' | 's' | 'x' | 'R' | 'c') => {
            return _resource(browser, input);
        }
        key => _navigate(browser, key),
    };
    Ok(action)
}

fn _navigate(browser: &mut Browser, key: KeyCode) -> Option<Action> {
    match key {
        KeyCode::Tab => {
            browser.kind = browser.kind.next();
            browser.query.clear();
            browser.rebuild();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            browser.move_cursor(false);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            browser.move_cursor(true);
        }
        KeyCode::Char(' ') if browser.kind != Kind::Network => {
            browser.toggle_mark();
        }
        KeyCode::Char('/') => browser.modal = Some(Modal::Query),
        KeyCode::Char('?') => {
            let viewer = Viewer::text("Keys", HELP);
            browser.modal = Some(Modal::View(viewer));
        }
        _ => (),
    }
    None
}

fn _resource(
    browser: &mut Browser,
    input: BrowserInput<'_, KeyCode>,
) -> Result<Option<Action>, Error> {
    let BrowserInput { engine, key } = input;
    if browser.kind == Kind::Image && key == KeyCode::Char('s') {
        browser.size_sort = !browser.size_sort;
        browser.rebuild();
        return Ok(None);
    }
    ensure!(browser.kind == Kind::Container, ContainersOnlySnafu);
    let row = browser.choose()?.clone();
    let action = match key {
        KeyCode::Char('l') => {
            let viewer =
                Viewer::logs(engine.clone(), browser.targets()?);
            show(browser, Modal::View(viewer))
        }
        KeyCode::Char('t') => {
            let viewer = Viewer::processes(engine.clone(), row);
            show(browser, Modal::View(viewer))
        }
        KeyCode::Char('c') => {
            let field = Field {
                intent: FieldIntent::Source(row),
                text: String::new(),
            };
            show(browser, Modal::Input(field))
        }
        KeyCode::Char('s') => Some(Action::Lifecycle {
            resource: row,
            action: Lifecycle::Start,
        }),
        KeyCode::Char('x') => {
            let action = Lifecycle::Stop;
            _lifecycle(browser, LifecycleTarget { row, action })
        }
        KeyCode::Char('R') => {
            let action = Lifecycle::Restart;
            _lifecycle(browser, LifecycleTarget { row, action })
        }
        _ => None,
    };
    Ok(action)
}

fn _open(browser: &mut Browser) -> Result<Option<Action>, Error> {
    let row = browser.choose()?.clone();
    let action = match (row.kind, row.state) {
        (Kind::Image, _) | (Kind::Container, State::Running) => {
            Action::Shell(ShellTarget {
                resource: row,
                start: false,
            })
        }
        (Kind::Volume | Kind::Network, _) => Action::Inspect(row),
        (Kind::Container, State::Stopped) => {
            let body = row.review();
            let shell = Action::Shell(ShellTarget {
                resource: row,
                start: true,
            });
            let viewer = Viewer::text("Start and open shell", &body);
            return Ok(show(
                browser,
                Modal::Review(Review::new(viewer, shell)),
            ));
        }
        (Kind::Container, State::Other) => {
            return ShellUnavailableSnafu { name: row.name }.fail();
        }
    };
    Ok(Some(action))
}

fn _lifecycle(
    browser: &mut Browser,
    target: LifecycleTarget,
) -> Option<Action> {
    let LifecycleTarget { row, action } = target;
    let viewer = Viewer::text(action.title(), &row.review());
    let review = Review::new(
        viewer,
        Action::Lifecycle {
            resource: row,
            action,
        },
    );
    show(browser, Modal::Review(review))
}
