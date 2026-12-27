use super::{
    Error,
    error::ReadDirSnafu,
    jobs::Job,
    state::{Action, ListKey, Mode, navigate},
};
use crate::system;
use ratatui::{crossterm::event::KeyCode, widgets::ListState};
use snafu::ResultExt;
use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub(super) struct Files {
    pub root: PathBuf,
    pub entries: Vec<Entry>,
    pub cursor: ListState,
    pub marked: tui::Marks<PathBuf>,
}

#[derive(Clone)]
pub(super) struct Entry {
    pub path: PathBuf,
    pub directory: bool,
}

impl Files {
    pub(super) fn open() -> Result<Self, Error> {
        let home = system::home()?;
        let downloads = home.join("Downloads");
        Self::_load(if downloads.is_dir() { downloads } else { home })
    }

    pub(super) fn enter(
        &mut self,
        path: PathBuf,
    ) -> Result<(), Error> {
        let next = Self::_load(path)?;
        self.root = next.root;
        self.entries = next.entries;
        self.cursor = next.cursor;
        Ok(())
    }

    pub(super) fn selected(&self) -> Option<&Entry> {
        self.cursor
            .selected()
            .and_then(|index| self.entries.get(index))
    }

    pub(super) fn toggle(&mut self) {
        if let Some(entry) =
            self.selected().filter(|entry| !entry.directory)
        {
            self.marked.toggle(entry.path.clone());
        }
    }

    pub(super) fn picked(&self) -> Vec<PathBuf> {
        self.marked.picks(
            self.selected()
                .filter(|entry| !entry.directory)
                .map(|entry| &entry.path),
        )
    }

    pub(super) fn key(
        &mut self,
        key: KeyCode,
    ) -> (Option<Mode>, Action) {
        match key {
            KeyCode::Esc => {
                return (Some(Mode::Browse), Action::Continue);
            }
            KeyCode::Char(' ') => self.toggle(),
            KeyCode::Enter => return (None, self._enter()),
            KeyCode::Char('r') => return (None, self._review()),
            _ => {
                let count = self.entries.len();
                navigate(&mut self.cursor, ListKey { key, count });
            }
        }
        (None, Action::Continue)
    }

    // a directory opens, anything else reviews what's marked
    fn _enter(&self) -> Action {
        self.selected().filter(|entry| entry.directory).map_or_else(
            || self._review(),
            |entry| {
                Action::work(Job::Directory(
                    self.clone(),
                    entry.path.clone(),
                ))
            },
        )
    }

    fn _review(&self) -> Action {
        let paths = self.picked();
        if paths.is_empty() {
            Action::Continue
        } else {
            Action::work(Job::Import(paths))
        }
    }

    fn _load(root: PathBuf) -> Result<Self, Error> {
        let mut entries = Vec::new();
        if let Some(parent) = root.parent() {
            entries.push(Entry {
                path: parent.to_owned(),
                directory: true,
            });
        }
        let mut children = fs::read_dir(&root)
            .and_then(|listing| {
                listing.map(_entry).collect::<io::Result<Vec<_>>>()
            })
            .context(ReadDirSnafu { path: &root })?;
        children
            .retain(|entry| entry.directory || _is_font(&entry.path));
        children.sort_unstable_by(|left, right| {
            (!left.directory, &left.path)
                .cmp(&(!right.directory, &right.path))
        });
        entries.extend(children);
        let cursor = ListState::default()
            .with_selected((!entries.is_empty()).then_some(0));
        Ok(Self {
            root,
            entries,
            cursor,
            marked: tui::Marks::default(),
        })
    }
}

fn _entry(entry: io::Result<fs::DirEntry>) -> io::Result<Entry> {
    let entry = entry?;
    let directory = entry.file_type()?.is_dir();
    Ok(Entry {
        path: entry.path(),
        directory,
    })
}

fn _is_font(path: &Path) -> bool {
    path.extension().and_then(OsStr::to_str).is_some_and(|ext| {
        ["otf", "ttf", "ttc", "otc"]
            .iter()
            .any(|kind| ext.eq_ignore_ascii_case(kind))
    })
}
