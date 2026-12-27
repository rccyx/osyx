use super::{
    _text, Detail, Error, Popup, State,
    error::{ListSnafu, OpenSnafu, UnconfiguredSnafu},
    picker::{Choice, Picker},
    worker::{Batch, Operation, Outcome},
};
use crate::{
    files,
    gpg::{Key, Mode},
};
use snafu::{OptionExt, ResultExt};
use std::path::Path;

struct Replacement {
    _operation: Operation,
    _action: &'static str,
    _text: String,
}

const NOTICE: &str =
    "Sources are removed after their replacements are published.";

impl State {
    pub(super) fn choose(&mut self, choice: Choice) {
        if let Err(error) = self._choose(choice) {
            self._error(&error);
        }
    }

    pub(super) fn tick(&mut self) {
        if let Some(search) = &mut self._search
            && let Some(error) = search.tick(&mut self._cursor)
        {
            self._error(&error);
        }
        let Some(task) = self._task.as_ref() else {
            return;
        };
        if let Some(progress) = task.progress.try_iter().last() {
            self._message = progress;
        }
        let Some(result) = task.finish() else { return };
        self._task = None;
        match result {
            Ok(outcome) => self._finished(outcome),
            Err(error) => self._error(&error),
        }
    }

    pub(super) fn change(
        &mut self,
        path: &Path,
    ) -> Result<(), Error> {
        let directory =
            file_tree::directory(path).context(OpenSnafu { path })?;
        let entries = _list(&directory)?;
        self.close_search();
        self._entries = entries;
        self._directory = directory;
        self._cursor.select_first();
        Ok(())
    }

    pub(super) fn open(&mut self) -> Result<(), Error> {
        let Some(entry) = self
            ._cursor
            .selected()
            .and_then(|index| self.rows().get(index))
        else {
            return Ok(());
        };
        let path = entry.path.clone();
        if entry.kind.is_dir() {
            return self.change(&path);
        }
        self._start(Operation::Inspect(path));
        Ok(())
    }

    pub(super) fn reload(&mut self) -> Result<(), Error> {
        self.close_search();
        let path = self._selected().map(Path::to_path_buf);
        self._entries = _list(&self._directory)?;
        let index = self
            ._entries
            .iter()
            .position(|entry| Some(&entry.path) == path.as_ref());
        let first = (!self._entries.is_empty()).then_some(0);
        self._cursor.select(index.or(first));
        Ok(())
    }

    pub(super) fn review_decryption(&mut self) -> Result<(), Error> {
        let jobs = self
            ._picks()?
            .iter()
            .map(|path| files::Restore::plan(path))
            .collect::<Result<Vec<_>, _>>()?;
        let destinations = jobs
            .iter()
            .map(|job| job.describe(&self._directory))
            .collect::<Vec<_>>()
            .join("\n");
        self._replacement(Replacement {
            _operation: Operation::Batch(Batch::Decrypt(jobs)),
            _action: "Review decryption",
            _text: destinations,
        });
        Ok(())
    }

    fn _finished(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::Results(results) => self._results(&results),
            Outcome::Detail { title, content } => {
                self._message.clear();
                self._popup = Popup::Detail {
                    title,
                    content,
                    scroll: 0,
                };
            }
            Outcome::Keys(keys) => {
                self._keys = keys;
                self.choose(Choice::Keyring);
            }
            Outcome::Default(fingerprint) => {
                self._config.default_key = Some(fingerprint);
                "Default key saved".clone_into(&mut self._message);
            }
        }
    }

    // one result fits the status line, several get their own popup
    fn _results(&mut self, results: &[String]) {
        self._marked.clear();
        if let Err(error) = self.reload() {
            self._error(&error);
            return;
        }
        if let [message] = results {
            self._message.clone_from(message);
            return;
        }
        self._message = format!("{} completed", results.len());
        self._popup = Popup::Detail {
            title: "Results",
            content: Detail::Text(results.join("\n")),
            scroll: 0,
        };
    }

    fn _choose(&mut self, choice: Choice) -> Result<(), Error> {
        match choice {
            Choice::DefaultKey => {
                let key = self._config.key(&self._keys)?;
                self._review(vec![key.context(UnconfiguredSnafu)?])?;
            }
            Choice::RecipientGroup(keys) => self._review(keys)?,
            Choice::Passphrase => self._review(Vec::new())?,
            Choice::OtherKeys
            | Choice::SetDefault
            | Choice::SigningKey => {
                self._popup =
                    Popup::Pick(Picker::keys(&self._keys, &choice));
            }
            Choice::DefaultCandidate(key) => {
                let current = self._default_label();
                let text = format!(
                    "Current\n{current}\n\nNew\n{}",
                    key.label()
                );
                self._popup = Popup::Default { key, text };
            }
            Choice::SignWith(key) => {
                let paths = self._picks()?;
                let fingerprint = key.fingerprint;
                let batch = Batch::Sign { paths, fingerprint };
                self._start(Operation::Batch(batch));
            }
            Choice::Keyring => {
                let text = self
                    ._keys
                    .iter()
                    .map(Key::description)
                    .collect::<Vec<_>>()
                    .join("\n");
                self._popup = _text("Keyring", text);
            }
            Choice::Recipient(_) | Choice::Browse => {}
        }
        Ok(())
    }

    // no keys means passphrase mode
    fn _review(&mut self, keys: Vec<Key>) -> Result<(), Error> {
        let jobs = files::plan(&self._picks()?)?;
        let destinations = jobs
            .iter()
            .map(|job| {
                let source =
                    files::label(&job.source, &self._directory);
                let output =
                    files::label(&job.output, &self._directory);
                format!("{source} → {output}")
            })
            .collect::<Vec<_>>()
            .join("\n");
        let access = if keys.is_empty() {
            "File passphrase".to_owned()
        } else {
            keys.iter().map(Key::label).collect::<Vec<_>>().join("\n")
        };
        let mode = if keys.is_empty() {
            Mode::Passphrase
        } else {
            Mode::Recipients(
                keys.into_iter().map(|key| key.fingerprint).collect(),
            )
        };
        self._replacement(Replacement {
            _operation: Operation::Batch(Batch::Encrypt {
                jobs,
                mode,
            }),
            _action: "Review encryption",
            _text: format!(
                "Can open the output\n{access}\n\n{destinations}"
            ),
        });
        Ok(())
    }

    fn _replacement(&mut self, replacement: Replacement) {
        let Replacement {
            _operation: operation,
            _action: action,
            _text: text,
        } = replacement;
        self._popup = Popup::Review {
            operation,
            action,
            text: format!("{NOTICE}\n\n{text}"),
            scroll: 0,
        };
    }
}

// directories first, then by path
fn _list(path: &Path) -> Result<Vec<file_tree::Entry>, Error> {
    let mut entries = file_tree::visible(path, Some(1))
        .collect::<Result<Vec<_>, _>>()
        .context(ListSnafu { path })?;
    entries.sort_unstable_by(|left, right| {
        right
            .kind
            .is_dir()
            .cmp(&left.kind.is_dir())
            .then_with(|| left.path.cmp(&right.path))
    });
    Ok(entries)
}
