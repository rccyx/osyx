use super::{
    Error, State,
    error::{DuplicateSnafu, NoPaneSnafu, NothingSelectedSnafu},
    pane::{Pane, Pinned},
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    collections::BTreeSet,
    ffi::{OsStr, OsString},
    fs::File,
    path::PathBuf,
};
use tui::Marks;

pub struct Marked {
    pub index: usize,
    pub relative: PathBuf,
    pub path: PathBuf,
    pub dir: File,
    pub names: Marks<OsString>,
}

pub struct Source<'a> {
    pub dir: &'a File,
    pub path: PathBuf,
    pub names: Vec<OsString>,
}

impl State {
    pub fn mark(&mut self) -> Result<(), Error> {
        // borrow the pane field alone so marks stay mutable below
        let pane = self
            .panes
            .get(self.active)
            .context(NoPaneSnafu { index: self.active })?;
        let Some(name) = pane.selected().map(|row| row.name.clone())
        else {
            return Ok(());
        };
        pane.check()?;
        let path = pane.path();
        if let Some(marked) =
            self.marked.iter_mut().find(|marked| marked.path == path)
        {
            pane.check_at(Pinned {
                relative: &pane.relative,
                dir: &marked.dir,
            })?;
            marked.names.toggle(name);
            self.marked
                .retain(|marked| !marked.names.entries().is_empty());
            return Ok(());
        }
        let mut names = Marks::default();
        names.toggle(name);
        self.marked.push(Marked {
            index: self.active,
            relative: pane.relative.clone(),
            path,
            dir: pane.dir.try_clone().context(DuplicateSnafu)?,
            names,
        });
        Ok(())
    }

    pub fn marked_count(&self) -> usize {
        self.marked
            .iter()
            .map(|marked| marked.names.entries().len())
            .sum()
    }

    pub fn default_target(&self) -> usize {
        self.marked.first().map_or_else(
            || 1_usize.saturating_sub(self.active),
            |marked| 1_usize.saturating_sub(marked.index),
        )
    }

    pub fn picks(&self) -> Result<Vec<OsString>, Error> {
        let pane = self.pane()?;
        let path = pane.path();
        let Some(marked) =
            self.marked.iter().find(|marked| marked.path == path)
        else {
            return Ok(pane
                .selected()
                .map(|row| row.name.clone())
                .into_iter()
                .collect());
        };
        pane.check_at(Pinned {
            relative: &pane.relative,
            dir: &marked.dir,
        })?;
        Ok(marked.names.entries().to_vec())
    }

    pub fn sources(&self) -> Result<Vec<Source<'_>>, Error> {
        if self.marked.is_empty() {
            return self._focused();
        }
        let paths: BTreeSet<PathBuf> = self
            .marked
            .iter()
            .flat_map(|marked| {
                marked
                    .names
                    .entries()
                    .iter()
                    .map(|name| marked.path.join(name))
            })
            .collect();
        let mut sources = Vec::new();
        for marked in &self.marked {
            self._marked_pane(marked)?.check_at(Pinned {
                relative: &marked.relative,
                dir: &marked.dir,
            })?;
            let names = _outermost(marked, &paths);
            sources.extend((!names.is_empty()).then(|| Source {
                dir: &marked.dir,
                path: marked.path.clone(),
                names,
            }));
        }
        Ok(sources)
    }

    pub fn clear_renamed_marks(
        &mut self,
        old_name: &OsStr,
    ) -> Result<(), Error> {
        let path = self.pane()?.path();
        let old = path.join(old_name);
        self.marked.retain(|marked| {
            marked.path != path && !marked.path.starts_with(&old)
        });
        Ok(())
    }

    fn _focused(&self) -> Result<Vec<Source<'_>>, Error> {
        let pane = self.pane()?;
        pane.check()?;
        let names = self.picks()?;
        ensure!(!names.is_empty(), NothingSelectedSnafu);
        Ok(vec![Source {
            dir: &pane.dir,
            path: pane.path(),
            names,
        }])
    }

    fn _marked_pane(&self, marked: &Marked) -> Result<&Pane, Error> {
        self.panes.get(marked.index).context(NoPaneSnafu {
            index: marked.index,
        })
    }
}

// a marked folder already carries its marked descendants
fn _outermost(
    marked: &Marked,
    paths: &BTreeSet<PathBuf>,
) -> Vec<OsString> {
    marked
        .names
        .entries()
        .iter()
        .filter(|name| {
            !marked
                .path
                .join(name)
                .ancestors()
                .skip(1)
                .any(|ancestor| paths.contains(ancestor))
        })
        .cloned()
        .collect()
}
