use super::{
    Error,
    error::{DirectorySnafu, EntrySnafu, ListSnafu, NameSnafu},
};
use crate::remote::Entry;
use ratatui::widgets::ListState;
use snafu::{OptionExt, ResultExt};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tui::Marks;

#[derive(Default)]
pub(super) struct Browser {
    pub rows: Vec<Entry>,
    pub selection: ListState,
    pub marked: Marks<String>,
    pub filter: String,
}

pub(super) fn local(root: &Path) -> Result<Vec<Entry>, Error> {
    let mut rows = Vec::new();
    for entry in
        file_tree::list(root).context(ListSnafu { path: root })?
    {
        let metadata = fs::metadata(&entry.path)
            .context(EntrySnafu { path: &entry.path })?;
        let name = entry
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .context(NameSnafu { path: &entry.path })?
            .to_owned();
        rows.push(Entry {
            key: name.clone(),
            name,
            directory: metadata.is_dir(),
            size: metadata.len(),
            modified: String::new(),
            etag: None,
        });
    }
    rows.sort_by(|a, b| {
        b.directory
            .cmp(&a.directory)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(rows)
}

pub(super) fn directory(path: &Path) -> Result<PathBuf, Error> {
    file_tree::directory(path).context(DirectorySnafu { path })
}

impl Browser {
    pub fn visible(&self) -> impl Iterator<Item = &Entry> {
        let filter = self.filter.to_lowercase();
        self.rows.iter().filter(move |row| {
            row.name.to_lowercase().contains(&filter)
        })
    }

    pub fn selected(&self) -> Option<&Entry> {
        self.visible().nth(self.selection.selected()?)
    }

    pub fn replace(&mut self, rows: Vec<Entry>) {
        self.rows = rows;
        self.marked.clear();
        self.filter.clear();
        self.selection.select((!self.rows.is_empty()).then_some(0));
    }

    pub fn navigate(&mut self, forward: bool) {
        let count = self.visible().count();
        tui::navigate(
            &mut self.selection,
            tui::Movement {
                count,
                forward,
                wrap: false,
            },
        );
    }

    pub fn mark(&mut self) {
        if let Some(key) = self.selected().map(|row| row.key.clone())
        {
            self.marked.toggle(key);
            self.navigate(true);
        }
    }

    pub fn picks(&self) -> Vec<Entry> {
        if self.marked.entries().is_empty() {
            return self.selected().cloned().into_iter().collect();
        }
        self.rows
            .iter()
            .filter(|row| self.marked.entries().contains(&row.key))
            .cloned()
            .collect()
    }
}
