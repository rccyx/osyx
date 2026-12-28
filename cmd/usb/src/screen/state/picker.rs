use ratatui::{
    crossterm::event::{KeyCode, KeyEvent},
    widgets::ListState,
};
use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
};
use tui::{Movement, TextBox};

const IMAGES: [&str; 3] = ["iso", "img", "raw"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Open,
    Save,
}

pub enum Kind {
    Folder,
    Image(u64),
}

pub struct Entry {
    pub name: String,
    pub kind: Kind,
}

// finds a file by typing, by arrows or both
pub struct Picker {
    pub input: TextBox,
    pub purpose: Purpose,
    pub entries: Vec<Entry>,
    pub cursor: ListState,
    pub error: String,
    _home: PathBuf,
    // what's typed is a new file's name, so it follows into a folder
    _naming: bool,
}

impl Picker {
    pub fn open(home: PathBuf) -> Self {
        Self::_new(home, Purpose::Open)
    }

    pub fn save(home: PathBuf, name: &str) -> Self {
        let mut picker = Self::_new(home, Purpose::Save);
        picker._type(format!("~/{name}"));
        picker
    }

    // the path, once it's one that can be used
    pub fn key(&mut self, key: KeyEvent) -> Option<PathBuf> {
        match key.code {
            KeyCode::Up => self._navigate(false),
            KeyCode::Down => self._navigate(true),
            KeyCode::Tab => self._complete(),
            KeyCode::Enter if self.purpose == Purpose::Open => {
                return self._chosen();
            }
            KeyCode::Enter => return self._named(),
            _ if self.input.key(key) => self._refresh(),
            _ => (),
        }
        None
    }

    fn _new(home: PathBuf, purpose: Purpose) -> Self {
        let mut picker = Self {
            input: TextBox::default(),
            purpose,
            entries: Vec::new(),
            cursor: ListState::default(),
            error: String::new(),
            _home: home,
            _naming: false,
        };
        picker._type("~/".into());
        picker
    }

    fn _type(&mut self, text: String) {
        self.input = TextBox::new(text);
        self._refresh();
    }

    fn _navigate(&mut self, forward: bool) {
        tui::navigate(
            &mut self.cursor,
            Movement {
                count: self.entries.len(),
                forward,
                wrap: true,
            },
        );
    }

    fn _complete(&mut self) {
        let Some(entry) = self._selected() else {
            return;
        };
        let (folder, typed) = self._split();
        let text = match entry.kind {
            Kind::Image(_) => format!("{folder}{}", entry.name),
            Kind::Folder if self._naming => {
                format!("{folder}{}/{typed}", entry.name)
            }
            Kind::Folder => format!("{folder}{}/", entry.name),
        };
        self._type(text);
    }

    fn _chosen(&mut self) -> Option<PathBuf> {
        if let Some(entry) = self._selected() {
            let image = matches!(entry.kind, Kind::Image(_));
            self._complete();
            return image.then(|| self._expand(self.input.value()));
        }
        let path = self._expand(self.input.value());
        if path.is_file() {
            return Some(path);
        }
        if path.is_dir() && !self.input.value().ends_with('/') {
            self._type(format!("{}/", self.input.value()));
        } else {
            self.error =
                format!("There's no image at {}", self.input.value());
        }
        None
    }

    fn _named(&mut self) -> Option<PathBuf> {
        let text = self.input.value();
        let path = self._expand(text);
        self.error = if text.is_empty()
            || text.ends_with('/')
            || path.is_dir()
        {
            "Type a name for the backup".into()
        } else if path.exists() {
            format!("{text} already exists")
        } else if !path.parent().is_some_and(Path::is_dir) {
            format!("There's no folder for {text}")
        } else {
            return Some(path);
        };
        None
    }

    fn _refresh(&mut self) {
        let (folder, typed) = self._split();
        let (entries, naming, error) = match self._find(typed) {
            Ok((entries, naming)) => (entries, naming, String::new()),
            Err(error) if !folder.is_empty() => {
                let error = format!("can't open {folder}: {error}");
                (Vec::new(), false, error)
            }
            Err(_) => (Vec::new(), false, String::new()),
        };
        self.cursor.select((!entries.is_empty()).then_some(0));
        self.entries = entries;
        self._naming = naming;
        self.error = error;
    }

    fn _find(&self, typed: &str) -> io::Result<(Vec<Entry>, bool)> {
        let entries = self._list(typed)?;
        if self.purpose == Purpose::Save && entries.is_empty() {
            return Ok((self._list("")?, true));
        }
        Ok((entries, false))
    }

    fn _list(&self, typed: &str) -> io::Result<Vec<Entry>> {
        let (folder, _) = self._split();
        let typed = typed.to_lowercase();
        let mut entries: Vec<_> = fs::read_dir(self._expand(folder))?
            .flatten()
            .filter_map(|file| {
                let name = file.file_name().into_string().ok()?;
                let hidden =
                    name.starts_with('.') && !typed.starts_with('.');
                let matching =
                    !hidden && name.to_lowercase().contains(&typed);
                let kind = matching
                    .then(|| self._kind(&file.path()))
                    .flatten()?;
                Some(Entry { name, kind })
            })
            .collect();
        entries.sort_by_cached_key(|entry| {
            let folder = matches!(entry.kind, Kind::Folder);
            (folder, entry.name.to_lowercase())
        });
        Ok(entries)
    }

    fn _kind(&self, path: &Path) -> Option<Kind> {
        let meta = fs::metadata(path).ok()?;
        if meta.is_dir() {
            return Some(Kind::Folder);
        }
        let image = self.purpose == Purpose::Open
            && meta.is_file()
            && path.extension().is_some_and(_image);
        image.then_some(Kind::Image(meta.len()))
    }

    fn _selected(&self) -> Option<&Entry> {
        self.entries.get(self.cursor.selected()?)
    }

    fn _split(&self) -> (&str, &str) {
        let text = self.input.value();
        text.rfind('/')
            .and_then(|slash| {
                text.split_at_checked(slash.saturating_add(1))
            })
            .unwrap_or(("", text))
    }

    fn _expand(&self, text: &str) -> PathBuf {
        match text.strip_prefix('~') {
            Some("") => self._home.clone(),
            Some(rest) if rest.starts_with('/') => {
                self._home.join(rest.trim_start_matches('/'))
            }
            _ => PathBuf::from(text),
        }
    }
}

fn _image(extension: &OsStr) -> bool {
    IMAGES
        .iter()
        .any(|image| extension.eq_ignore_ascii_case(image))
}

#[cfg(test)]
#[path = "../../../tests/unit/picker.rs"]
mod tests;
