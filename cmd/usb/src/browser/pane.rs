use super::{
    Error,
    error::{
        CurrentDirSnafu, DirectoryChangedSnafu, DuplicateSnafu,
        InspectDirectorySnafu, RelativeSnafu, RootSnafu,
    },
    files::{self, Entry, Kind},
};
use crate::storage::Mount;
use ratatui::widgets::ListState;
use snafu::{ResultExt, ensure};
use std::{
    ffi::OsStr,
    fs::File,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

pub struct Pane {
    pub root: PathBuf,
    pub relative: PathBuf,
    pub dir: File,
    pub rows: Vec<Entry>,
    pub cursor: ListState,
    pub readonly: bool,
    _root: File,
    _usb: bool,
}

#[derive(Clone, Copy)]
pub struct Pinned<'a> {
    pub relative: &'a Path,
    pub dir: &'a File,
}

impl Pane {
    pub fn local() -> Result<Self, Error> {
        let root = File::open("/").context(RootSnafu)?;
        let current = std::env::current_dir()
            .and_then(|path| path.canonicalize())
            .context(CurrentDirSnafu)?;
        let relative = current
            .strip_prefix("/")
            .context(RelativeSnafu { path: &current })?
            .to_path_buf();
        let dir = files::directory(&root, &relative)?;
        let mut pane = Self {
            root: "/".into(),
            relative,
            dir,
            rows: Vec::new(),
            cursor: ListState::default(),
            readonly: false,
            _root: root,
            _usb: false,
        };
        pane.reload()?;
        Ok(pane)
    }

    pub fn usb(mount: &Mount) -> Result<Self, Error> {
        let root = mount.fd.try_clone().context(DuplicateSnafu)?;
        let mut pane = Self {
            root: mount.root.clone(),
            relative: PathBuf::new(),
            dir: root.try_clone().context(DuplicateSnafu)?,
            rows: Vec::new(),
            cursor: ListState::default(),
            readonly: false,
            _root: root,
            _usb: true,
        };
        pane.reload()?;
        Ok(pane)
    }

    pub fn selected(&self) -> Option<&Entry> {
        self.rows.get(self.cursor.selected()?)
    }

    pub fn path(&self) -> PathBuf {
        self.root.join(&self.relative)
    }

    pub fn check(&self) -> Result<(), Error> {
        self.check_at(Pinned {
            relative: &self.relative,
            dir: &self.dir,
        })
    }

    pub fn check_at(&self, pinned: Pinned<'_>) -> Result<(), Error> {
        let path = self.root.join(pinned.relative);
        let actual = self
            ._open(pinned.relative)?
            .metadata()
            .context(InspectDirectorySnafu { path: &path })?;
        let expected = pinned
            .dir
            .metadata()
            .context(InspectDirectorySnafu { path: &path })?;
        ensure!(
            actual.dev() == expected.dev()
                && actual.ino() == expected.ino(),
            DirectoryChangedSnafu { path }
        );
        Ok(())
    }

    pub fn refresh(&mut self) -> Result<(), Error> {
        if self.check().is_ok() {
            return self.reload();
        }
        let parent = self
            .relative
            .ancestors()
            .skip(1)
            .find(|parent| self._open(parent).is_ok())
            .map(Path::to_path_buf);
        if let Some(parent) = parent {
            return self._change(parent);
        }
        self.check()?;
        self.reload()
    }

    pub fn reload(&mut self) -> Result<(), Error> {
        let selected =
            self.selected().map(|entry| entry.name.clone());
        self.readonly = files::readonly(&self.dir)?;
        self.rows = files::entries(&self.dir)?;
        self.rows.sort_by(|a, b| {
            (b.kind == Kind::Directory)
                .cmp(&(a.kind == Kind::Directory))
                .then(a.name.cmp(&b.name))
        });
        self.select(selected.as_deref());
        Ok(())
    }

    pub fn select(&mut self, name: Option<&OsStr>) {
        self.cursor.select(
            name.and_then(|name| {
                self.rows.iter().position(|row| row.name == name)
            })
            .or_else(|| (!self.rows.is_empty()).then_some(0)),
        );
    }

    pub fn navigate(&mut self, forward: bool) {
        tui::navigate(
            &mut self.cursor,
            tui::Movement {
                count: self.rows.len(),
                forward,
                wrap: true,
            },
        );
    }

    pub fn enter(&mut self) -> Result<(), Error> {
        let Some(row) =
            self.selected().filter(|row| row.kind == Kind::Directory)
        else {
            return Ok(());
        };
        self._change(self.relative.join(&row.name))
    }

    pub fn parent(&mut self) -> Result<(), Error> {
        let Some(parent) = self.relative.parent() else {
            return Ok(());
        };
        let child =
            self.relative.file_name().map(OsStr::to_os_string);
        self._change(parent.to_path_buf())?;
        self.select(child.as_deref());
        Ok(())
    }

    fn _change(&mut self, path: PathBuf) -> Result<(), Error> {
        self.dir = self._open(&path)?;
        self.relative = path;
        self.cursor.select(None);
        self.reload()
    }

    fn _open(&self, path: &Path) -> Result<File, Error> {
        let dir = if self._usb {
            files::usb_directory(&self._root, path)?
        } else {
            files::directory(&self._root, path)?
        };
        Ok(dir)
    }
}

#[cfg(test)]
#[path = "../../tests/unit/browser/keyboard/mod.rs"]
mod tests;
