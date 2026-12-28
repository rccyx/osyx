use super::{
    form::Form,
    state::{Popup, State},
};
use ::tui::{Highlight, Panel, Scene, Theme};
use gpg_store::{Key, Name};
use ratatui::{
    Frame,
    layout::Constraint,
    style::{Color, Style},
    text::Line,
    widgets::{Clear, List, ListItem, Paragraph, Wrap},
};

const KEYS_TITLE: &str =
    " Select GPG secret key · Enter reviews selection ";

const HELP: &str = "↑↓ / j k      Select account\n\
    Enter         Unlock selected account through GPG, then copy\n\
    y             Copy current code through native Wayland\n\
    l             Lock and drop app-owned secret buffers\n\
    a / e         Add account / replace secret\n\
    d             Remove account\n\
    /             Search account names\n\
    i             Initialize store with an explicit GPG key\n\
    Esc           Cancel / quit\n\n\
    Codes: six digits, SHA-1, 30-second period.\n\
    GPG agent handles passphrases. Clipboard copy is marked sensitive.";

pub(super) fn draw(frame: &mut Frame<'_>, scene: Scene<&mut State>) {
    let Scene { state, theme } = scene;
    let Some(popup) = &mut state.popup else {
        return;
    };
    let area = frame.area().centered(
        Constraint::Length(
            frame.area().width.saturating_sub(6).min(92),
        ),
        Constraint::Length(
            frame.area().height.saturating_sub(4).min(20),
        ),
    );
    frame.render_widget(Clear, area);
    if let Popup::Keys { keys, selection } = popup {
        frame.render_stateful_widget(
            _keys(theme, keys),
            area,
            selection,
        );
        return;
    }
    let (title, text) = _text(popup);
    let block = theme.panel(Panel {
        title,
        focused: true,
    });
    frame.render_widget(
        Paragraph::new(text).block(block).wrap(Wrap { trim: false }),
        area,
    );
}

fn _keys(theme: Theme, keys: &[Key]) -> List<'static> {
    let rows: Vec<ListItem<'static>> =
        keys.iter().map(_key).collect();
    let block = theme.panel(Panel {
        title: KEYS_TITLE,
        focused: true,
    });
    theme.select(Highlight {
        list: List::new(rows).block(block),
        focused: true,
    })
}

// keys that can't encrypt stay listed but dimmed, so none goes missing
fn _key(key: &Key) -> ListItem<'static> {
    let (suffix, color) = if key.usable {
        ("", Color::Gray)
    } else {
        (" · unavailable for encryption", Color::DarkGray)
    };
    ListItem::new(vec![
        Line::raw(format!("{}{suffix}", key.identity)),
        Line::raw(key.fingerprint.clone()),
        Line::raw(""),
    ])
    .style(Style::default().fg(color))
}

fn _text(popup: &Popup) -> (&'static str, String) {
    match popup {
        Popup::Edit(form) => _edit(form),
        Popup::Remove(name) => (" Remove account ", _remove(name)),
        Popup::Initialize(key) => {
            (" Confirm encryption key ", _initialize(key))
        }
        Popup::Help => (" TFA · help ", HELP.into()),
        Popup::Keys { .. } => unreachable!(),
    }
}

// the secret only ever shows as dots, capped so its length stays vague
fn _edit(form: &Form) -> (&'static str, String) {
    let title = if form.editing.is_some() {
        " Change secret "
    } else {
        " Add account "
    };
    let (name_mark, secret_mark) = if form.focus_secret {
        ("", " ◂")
    } else {
        (" ◂", "")
    };
    let dots = "•".repeat(form.secret.chars().count().min(64));
    let text = format!(
        "Account{name_mark}\n{}\n\nBase32 secret{secret_mark}\n{dots}\n\n\
         Tab: switch field · Enter: save · Esc: cancel",
        form.name
    );
    (title, text)
}

fn _remove(name: &Name) -> String {
    format!("Delete {name}?\n\ny: remove · n/Esc: cancel")
}

fn _initialize(key: &Key) -> String {
    format!(
        "{}\n\n{}\n\n\
         This key will encrypt this store. Initialization verifies an \
         encrypt/decrypt round trip.\n\n\
         Keep a backup of this secret key.\n\n\
         y: initialize · n/Esc: cancel",
        key.identity, key.fingerprint
    )
}
