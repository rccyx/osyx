use super::{
    _visible_input, Error, POLL,
    error::InputSnafu,
    popup::{self, FormView},
};
use crate::prompt::{Fields, Prompt};
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind,
};
use snafu::ResultExt;
use tui::{Input, Scene, Session};

enum Step {
    Wait,
    Submit,
    Abandon,
}

struct Form<'a> {
    fields: &'a mut Fields,
    error: &'a mut Option<String>,
}

// false means the person backed out and the attempt should be canceled
pub fn answer(prompt: Prompt) -> Result<bool, Error> {
    let mut fields = Fields::new(prompt.username, true);
    if !_ask(&mut fields, &prompt)? {
        return Ok(false);
    }
    prompt.answer(fields)?;
    Ok(true)
}

fn _ask(fields: &mut Fields, prompt: &Prompt) -> Result<bool, Error> {
    let mut session = Session::open_tty(Input::Paste)?;
    let mut error = None;
    while !prompt.reply.is_closed() {
        session.draw(|frame, theme| {
            let view = FormView {
                title: &prompt.title,
                fields,
                note: None,
                error: error.as_deref(),
            };
            popup::form(frame, Scene { state: view, theme });
        })?;
        let Some(input) =
            tui::poll_event(POLL).context(InputSnafu)?
        else {
            continue;
        };
        if !_visible_input(&input, true)? {
            continue;
        }
        let form = Form {
            fields,
            error: &mut error,
        };
        match _step(form, input) {
            Step::Wait => (),
            Step::Submit => return Ok(true),
            Step::Abandon => return Ok(false),
        }
    }
    Ok(false)
}

fn _step(form: Form<'_>, input: Event) -> Step {
    match input {
        Event::Key(key) if key.kind == KeyEventKind::Press => {
            _key(form, key)
        }
        Event::Paste(text) => {
            let pasted = form.fields.paste(&text);
            *form.error =
                pasted.err().map(|failure| failure.to_string());
            Step::Wait
        }
        _ => Step::Wait,
    }
}

fn _key(form: Form<'_>, key: KeyEvent) -> Step {
    let Form { fields, error } = form;
    if tui::is_interrupt(key) || key.code == KeyCode::Esc {
        return Step::Abandon;
    }
    if key.code != KeyCode::Enter {
        fields.key(key);
        return Step::Wait;
    }
    match fields.validate() {
        Ok(()) => Step::Submit,
        Err(failure) => {
            *error = Some(failure.to_string());
            Step::Wait
        }
    }
}
