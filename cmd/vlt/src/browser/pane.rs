use crate::{
    error::{Result, RuleSnafu},
    store::{self, Entry, Search, Vlt},
};
use ratatui::widgets::ListState;
use snafu::OptionExt;
use std::path::{Path, PathBuf};
use tui::{Marks, Movement};

pub(super) struct Pane<'a> {
    pub(super) vlt: &'a Vlt,
    pub(super) path: PathBuf,
    pub(super) entries: Vec<Entry>,
    pub(super) cursor: ListState,
    pub(super) query: Option<String>,
    pub(super) marks: Marks<PathBuf>,
}

impl<'a> Pane<'a> {
    pub(super) fn open(vlt: &'a Vlt, path: PathBuf) -> Result<Self> {
        let mut pane = Self {
            vlt,
            path,
            entries: Vec::new(),
            cursor: ListState::default(),
            query: None,
            marks: Marks::default(),
        };
        pane.reload()?;
        Ok(pane)
    }

    pub(super) fn reload(&mut self) -> Result<()> {
        let selected =
            self.selected().map(|entry| entry.path.clone());
        self.entries = if self.path.is_absolute() {
            store::local_list(&self.path)?
        } else if let Some(query) = &self.query {
            self.vlt.search(Search {
                path: &self.path,
                query,
            })?
        } else {
            self.vlt.list(&self.path)?
        };
        let index = selected.and_then(|path| {
            self.entries.iter().position(|entry| entry.path == path)
        });
        self.cursor.select(
            index.or_else(|| (!self.entries.is_empty()).then_some(0)),
        );
        Ok(())
    }

    pub(super) fn selected(&self) -> Option<&Entry> {
        self.entries.get(self.cursor.selected()?)
    }

    pub(super) fn picks(&self) -> Result<Vec<Entry>> {
        self._resolve(
            self.marks
                .picks(self.selected().map(|entry| &entry.path)),
        )
    }

    pub(super) fn marked(&self) -> Result<Vec<Entry>> {
        self._resolve(self.marks.entries().to_vec())
    }

    fn _resolve(
        &self,
        mut paths: Vec<PathBuf>,
    ) -> Result<Vec<Entry>> {
        paths.sort_unstable();
        paths.into_iter().try_fold(Vec::new(), |entries, path| {
            self._pick(Pick { entries, path })
        })
    }

    fn _covered(entries: &[Entry], path: &Path) -> bool {
        entries.iter().any(|entry| {
            entry.directory && path.starts_with(&entry.path)
        })
    }

    fn _pick(
        &self,
        Pick { mut entries, path }: Pick,
    ) -> Result<Vec<Entry>> {
        if !Self::_covered(&entries, &path) {
            let entry = self._entry(&path)?.context(RuleSnafu {
                message: "a selected entry disappeared. Browse back to refresh the selection",
            })?;
            entries.push(entry);
        }
        Ok(entries)
    }

    pub(super) fn mark(&mut self) {
        if let Some(entry) = self.selected() {
            self.marks.toggle(entry.path.clone());
        }
    }

    pub(super) fn select_file(&mut self) {
        if let Some(entry) = self.selected()
            && !self.marks.entries().contains(&entry.path)
        {
            self.mark();
        }
    }

    pub(super) fn navigate(&mut self, forward: bool) {
        tui::navigate(
            &mut self.cursor,
            Movement {
                count: self.entries.len(),
                forward,
                wrap: true,
            },
        );
    }

    pub(super) fn parent(&mut self) -> Result<()> {
        if self.query.is_some() {
            self.query = None;
            return self.reload();
        }
        if let Some(parent) = self.path.parent() {
            return self.enter(parent.to_path_buf());
        }
        Ok(())
    }

    pub(super) fn enter(&mut self, path: PathBuf) -> Result<()> {
        let previous = std::mem::replace(&mut self.path, path);
        let query = self.query.take();
        if let Err(error) = self.reload() {
            self.path = previous;
            self.query = query;
            return Err(error);
        }
        Ok(())
    }

    fn _entry(&self, path: &Path) -> Result<Option<Entry>> {
        if let Some(entry) =
            self.entries.iter().find(|entry| entry.path == path)
        {
            return Ok(Some(entry.clone()));
        }
        let Some(parent) = path.parent() else {
            return Ok(None);
        };
        let rows = if self.path.is_absolute() {
            store::local_list(parent)?
        } else {
            self.vlt.list(parent)?
        };
        Ok(rows.into_iter().find(|entry| entry.path == path))
    }
}

struct Pick {
    entries: Vec<Entry>,
    path: PathBuf,
}
