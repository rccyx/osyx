use super::{
    Action, Browser, Field, FieldIntent, Modal, Review, Viewer,
    error::{Error, LoadingSnafu, RelativePathSnafu, UnhealthySnafu},
    stream::Scroll,
};
use crate::engine::{
    CopyRequest, Health, Kind, Plan, Resource, Scope, Warning,
};
use ratatui::crossterm::event::KeyCode;
use snafu::{OptionExt, ensure};
use std::path::PathBuf;

pub struct DialogInput {
    pub modal: Modal,
    pub key: KeyCode,
}

struct FieldInput {
    field: Field,
    key: KeyCode,
}

struct ReviewInput {
    review: Review,
    key: KeyCode,
}

#[derive(Clone, Copy)]
struct ViewportKey {
    key: KeyCode,
    page: usize,
}

const WIPE_PHRASE: &str = "WIPE";

const SIDEWAYS: u16 = 8;

pub(super) fn paste(browser: &mut Browser, text: &str) {
    let value = match &mut browser.modal {
        Some(Modal::Query) => &mut browser.query,
        Some(Modal::Input(field)) => &mut field.text,
        _ => return,
    };
    tui::append_paste(value, text);
    if matches!(browser.modal, Some(Modal::Query)) {
        browser.rebuild();
    }
}

pub(super) fn handle(
    browser: &mut Browser,
    input: DialogInput,
) -> Result<Option<Action>, Error> {
    let DialogInput { modal, key } = input;
    if key == KeyCode::Esc {
        return Ok(None);
    }
    let page = browser.page;
    match modal {
        Modal::Query if key == KeyCode::Enter => Ok(None),
        Modal::Query => {
            _text(&mut browser.query, key);
            browser.rebuild();
            Ok(show(browser, Modal::Query))
        }
        Modal::Wipe => _wipe(browser, key),
        Modal::Input(field) => {
            _field(browser, FieldInput { field, key })
        }
        Modal::Review(review) => {
            Ok(_review(browser, ReviewInput { review, key }))
        }
        Modal::View(mut viewer) => {
            _scroll(&mut viewer, ViewportKey { key, page });
            Ok(show(browser, Modal::View(viewer)))
        }
    }
}

pub(super) fn scope(
    browser: &mut Browser,
    scope: Scope,
) -> Result<Option<Action>, Error> {
    let inventory =
        browser.inventory.as_ref().context(LoadingSnafu)?;
    let warned =
        inventory.warnings.iter().any(Warning::blocks_cleanup);
    ensure!(
        matches!(browser.health, Health::Fresh) && !warned,
        UnhealthySnafu
    );
    let removal = Plan::from_inventory(inventory, scope);
    Ok(plan(browser, removal))
}

pub(super) fn show(
    browser: &mut Browser,
    modal: Modal,
) -> Option<Action> {
    browser.modal = Some(modal);
    None
}

pub(super) fn plan(
    browser: &mut Browser,
    plan: Plan,
) -> Option<Action> {
    let mut lines = Vec::new();
    if plan.unknown_age > 0 {
        lines.push(format!(
            "Skipped {} resources with unknown creation time",
            plan.unknown_age
        ));
    }
    let title = plan.title();
    if plan.targets.is_empty() {
        lines.push("No matching resources".into());
        let viewer = Viewer::text(title, &lines.join("\n"));
        return show(browser, Modal::View(viewer));
    }
    lines.push(format!("{} targets", plan.targets.len()));
    if plan.wipe() {
        lines.push(
            "Running containers in scope will be stopped.".into(),
        );
    }
    lines.push(String::new());
    lines.extend(plan.targets.iter().map(Resource::review));
    let viewer = Viewer::text(title, &lines.join("\n"));
    show(
        browser,
        Modal::Review(Review::new(viewer, Action::Remove(plan))),
    )
}

fn _wipe(
    browser: &mut Browser,
    key: KeyCode,
) -> Result<Option<Action>, Error> {
    let kind = match key {
        KeyCode::Char('1') => Some(Kind::Container),
        KeyCode::Char('2') => Some(Kind::Image),
        KeyCode::Char('3') => Some(Kind::Volume),
        KeyCode::Char('4') => None,
        _ => return Ok(show(browser, Modal::Wipe)),
    };
    scope(browser, Scope::Wipe(kind))
}

fn _field(
    browser: &mut Browser,
    input: FieldInput,
) -> Result<Option<Action>, Error> {
    let FieldInput { mut field, key } = input;
    if key != KeyCode::Enter || field.text.is_empty() {
        _text(&mut field.text, key);
        return Ok(show(browser, Modal::Input(field)));
    }
    match field.intent {
        FieldIntent::Source(_) if !field.text.starts_with('/') => {
            // keep the typed path so it can be fixed in place
            browser.modal = Some(Modal::Input(field));
            RelativePathSnafu.fail()
        }
        FieldIntent::Source(container) => {
            let intent = FieldIntent::Destination {
                container,
                source: field.text,
            };
            let text = String::new();
            Ok(show(browser, Modal::Input(Field { intent, text })))
        }
        FieldIntent::Destination { container, source } => {
            Ok(Some(Action::Copy(CopyRequest {
                container,
                source,
                destination: PathBuf::from(field.text),
            })))
        }
    }
}

fn _review(
    browser: &mut Browser,
    input: ReviewInput,
) -> Option<Action> {
    let ReviewInput { mut review, key } = input;
    let confirmed = review
        .confirmation
        .as_deref()
        .is_none_or(|text| text == WIPE_PHRASE);
    if key == KeyCode::Enter && confirmed {
        return Some(review.action);
    }
    let page = browser.page;
    _scroll(&mut review.viewer, ViewportKey { key, page });
    if let Some(confirmation) = &mut review.confirmation {
        _text(confirmation, key);
    }
    show(browser, Modal::Review(review))
}

fn _scroll(viewer: &mut Viewer, viewport: ViewportKey) {
    let ViewportKey { key, page } = viewport;
    let step = isize::try_from(page.max(1)).unwrap_or(isize::MAX);
    let delta = match key {
        KeyCode::Up => -1,
        KeyCode::Down => 1,
        KeyCode::PageUp => step.saturating_neg(),
        KeyCode::PageDown => step,
        KeyCode::Home => {
            viewer.top = Some(0);
            return;
        }
        KeyCode::End => {
            viewer.top = None;
            return;
        }
        KeyCode::Left => {
            viewer.horizontal =
                viewer.horizontal.saturating_sub(SIDEWAYS);
            return;
        }
        KeyCode::Right => {
            viewer.horizontal =
                viewer.horizontal.saturating_add(SIDEWAYS);
            return;
        }
        _ => return,
    };
    viewer.scroll(Scroll { delta, page });
}

fn _text(value: &mut String, key: KeyCode) {
    match key {
        KeyCode::Char(ch) if !ch.is_control() => value.push(ch),
        KeyCode::Backspace => {
            value.pop();
        }
        _ => (),
    }
}
