use super::error::{Error, ParseSnafu, ReadSnafu};
use crate::{notice, places};
use snafu::ResultExt;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use toml::{Table, Value};

pub struct Flavor {
    pub name: String,
    pub colors: Table,
    pub folder: PathBuf,
    _shipped: Option<PathBuf>,
}

pub struct Layer {
    _folder: PathBuf,
    _colors: Option<Table>,
}

pub struct Layers {
    pub personal: Option<Layer>,
    pub shipped: Option<Layer>,
}

pub const COLORS: &str = "desktop.toml";

const WALLPAPERS: [&str; 4] = [
    "background.jpg",
    "background.png",
    "background.jpeg",
    "background.webp",
];

impl Flavor {
    // a personal folder can hold only what's different, ours fills in the rest
    pub fn stack(name: &str, layers: Layers) -> Option<Self> {
        let shipped =
            layers.shipped.filter(|layer| layer._colors.is_some());
        let (colors, folder, shipped) =
            match (layers.personal, shipped) {
                (Some(personal), Some(shipped)) => {
                    let mut colors = shipped._colors?;
                    _merge(
                        &mut colors,
                        personal._colors.unwrap_or_default(),
                    );
                    (colors, personal._folder, Some(shipped._folder))
                }
                (Some(only), None) | (None, Some(only)) => {
                    (only._colors?, only._folder, None)
                }
                (None, None) => return None,
            };
        Some(Self {
            name: name.to_owned(),
            colors,
            folder,
            _shipped: shipped,
        })
    }

    pub fn wallpaper(&self) -> Option<PathBuf> {
        self._first(&WALLPAPERS)
    }

    pub fn file(&self, name: &str) -> Option<PathBuf> {
        self._first(&[name])
    }

    fn _first(&self, names: &[&str]) -> Option<PathBuf> {
        [Some(&self.folder), self._shipped.as_ref()]
            .into_iter()
            .flatten()
            .flat_map(|folder| {
                names.iter().map(move |name| folder.join(name))
            })
            .find(|path| path.is_file())
    }
}

pub fn layers(
    directory: &Path,
) -> Result<BTreeMap<String, Layer>, Error> {
    let mut found = BTreeMap::new();
    let folders = places::folders(directory)
        .context(ReadSnafu { path: directory })?;
    for (name, folder) in folders {
        match _colors(&folder.join(COLORS)) {
            Ok(colors) => {
                let layer = Layer {
                    _folder: folder,
                    _colors: colors,
                };
                found.insert(name, layer);
            }
            Err(error) => notice::warn(&format!(
                "{name} is skipped, {}",
                tui::error_chain(&error)
            )),
        }
    }
    Ok(found)
}

fn _colors(path: &Path) -> Result<Option<Table>, Error> {
    let text = match fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(None);
        }
        text => text.context(ReadSnafu { path })?,
    };
    toml::from_str(&text)
        .map(Some)
        .context(ParseSnafu { file: COLORS })
}

fn _merge(colors: &mut Table, changes: Table) {
    for (section, change) in changes {
        let Value::Table(theirs) = change else {
            colors.insert(section, change);
            continue;
        };
        let mut merged = match colors.remove(&section) {
            Some(Value::Table(ours)) => ours,
            _ => Table::new(),
        };
        merged.extend(theirs);
        colors.insert(section, Value::Table(merged));
    }
}
