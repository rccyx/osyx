use super::{
    Browser,
    state::{Confirmation, Focus, Form, Input, Popup, Review},
};
use crate::{
    editor,
    error::{Result, RuleSnafu},
    store::{self, Direction, Relocation},
};
use ratatui::crossterm::event::KeyCode;
use snafu::{OptionExt, ensure};
use std::ffi::OsStr;

impl Browser<'_> {
    pub(super) fn _form(&mut self, form: Form) {
        self.state.popup = Some(Popup::Input(form));
    }

    pub(super) fn _rename_form(&mut self) -> Result<()> {
        let entry = self.state.main.selected().cloned().context(
            RuleSnafu {
                message: "select a file or directory",
            },
        )?;
        let value = entry
            .name
            .to_str()
            .context(RuleSnafu {
                message: "filename isn't valid UTF-8",
            })?
            .to_owned();
        self._form(Form {
            kind: Input::Rename(entry),
            value,
        });
        Ok(())
    }

    pub(super) fn _delete_review(&mut self) -> Result<()> {
        let entries = self.state.main.picks()?;
        ensure!(
            !entries.is_empty(),
            RuleSnafu {
                message: "select something to delete"
            }
        );
        self.state.ask(Review::Delete(entries));
        Ok(())
    }

    pub(super) fn _popup(
        &mut self,
        PopupKey { popup, code }: PopupKey,
    ) -> Result<()> {
        if code == KeyCode::Esc {
            return Ok(());
        }
        match popup {
            Popup::Input(form) => {
                self._form_key(FormKey { form, code })
            }
            Popup::Review(review) => {
                self._review_key(ReviewKey { review, code })
            }
        }
    }

    fn _form_key(
        &mut self,
        FormKey { mut form, code }: FormKey,
    ) -> Result<()> {
        match code {
            KeyCode::Enter => return self._submit(form),
            KeyCode::Backspace => {
                form.value.pop();
            }
            KeyCode::Char(ch) if !ch.is_control() => {
                form.value.push(ch);
            }
            _ => (),
        }
        self._form(form);
        Ok(())
    }

    fn _review_key(
        &mut self,
        ReviewKey { mut review, code }: ReviewKey,
    ) -> Result<()> {
        match code {
            KeyCode::Enter if review.confirm => {
                return self._apply(review.operation);
            }
            KeyCode::Enter => return Ok(()),
            KeyCode::Left
            | KeyCode::Right
            | KeyCode::Tab
            | KeyCode::BackTab => review.confirm = !review.confirm,
            KeyCode::Up => {
                review.offset = review.offset.saturating_sub(1);
            }
            KeyCode::Down => {
                review.offset = review.offset.saturating_add(1);
            }
            _ => (),
        }
        self.state.popup = Some(Popup::Review(review));
        Ok(())
    }

    fn _submit(&mut self, form: Form) -> Result<()> {
        if let Err(error) = self._process(&form) {
            self._form(form);
            return Err(error);
        }
        self.state.focus = Focus::Main;
        self.state.status(String::new());
        self.state.main.reload()
    }

    fn _process(&mut self, form: &Form) -> Result<()> {
        let filename = OsStr::new(&form.value);
        let current = &self.state.main.path;
        match &form.kind {
            Input::NewDirectory => {
                self.vlt.mkdir(&store::named(current, filename)?)?;
            }
            Input::NewFile => self._new_text(filename)?,
            Input::Rename(entry) => {
                let parent =
                    entry.path.parent().context(RuleSnafu {
                        message: "entry has no parent directory",
                    })?;
                let destination = store::named(parent, filename)?;
                self.vlt.relocate(Relocation {
                    entry,
                    destination: &destination,
                })?;
                self.state.main.marks.clear();
            }
            Input::Search => {
                self.state.main.query = (!form.value.is_empty())
                    .then(|| form.value.clone());
            }
        }
        Ok(())
    }

    fn _new_text(&mut self, name: &OsStr) -> Result<()> {
        let logical = store::named(&self.state.main.path, name)?;
        let path = self.vlt.new_path(&logical)?;
        self._edit(editor::Request {
            path: &path,
            create: true,
        })
    }

    fn _apply(&mut self, operation: Review) -> Result<()> {
        let result = match operation {
            Review::Delete(entries) => self.vlt.remove(&entries),
            Review::Move {
                sources,
                destination,
            } => sources.iter().try_for_each(|entry| {
                self.vlt.relocate(Relocation {
                    entry,
                    destination: &destination.join(&entry.name),
                })
            }),
            Review::Transfer(transfer)
                if matches!(
                    transfer.direction,
                    Direction::Import
                ) =>
            {
                return self._start_import(transfer);
            }
            Review::Transfer(transfer) => {
                self.session.suspend(|| self.vlt.export(&transfer))
            }
        };
        self.state.close_picker();
        self.state.main.marks.clear();
        let refreshed = self.state.main.reload();
        result?;
        refreshed?;
        self.state.status("Done".into());
        Ok(())
    }
}

pub(super) struct PopupKey {
    pub(super) popup: Popup,
    pub(super) code: KeyCode,
}
struct FormKey {
    form: Form,
    code: KeyCode,
}
struct ReviewKey {
    review: Confirmation,
    code: KeyCode,
}
