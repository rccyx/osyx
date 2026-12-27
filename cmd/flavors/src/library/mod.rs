mod download;
mod error;
mod flavor;
mod source;

pub use error::Error;
pub use flavor::Flavor;

use crate::places::{self, Places};
use error::{
    DeleteSnafu, NoFlavorsSnafu, ReadSnafu, TakenSnafu, UnknownSnafu,
    UnownedSnafu,
};
use flavor::Layers;
use snafu::{OptionExt, ResultExt, ensure};
use source::Source;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    ops::Bound::{Excluded, Unbounded},
    path::Path,
};

pub struct Library<'a> {
    _places: &'a Places,
}

const FIRST: &str = "cinnabar";

impl<'a> Library<'a> {
    pub const fn new(places: &'a Places) -> Self {
        Self { _places: places }
    }

    pub fn flavors(&self) -> Result<BTreeMap<String, Flavor>, Error> {
        let mut shipped =
            flavor::layers(&self._places.shipped.flavors)?;
        let mut personal =
            flavor::layers(&self._places.personal.flavors)?;
        let names: BTreeSet<String> =
            shipped.keys().chain(personal.keys()).cloned().collect();
        let flavors: BTreeMap<_, _> = names
            .into_iter()
            .filter_map(|name| {
                let layers = Layers {
                    personal: personal.remove(&name),
                    shipped: shipped.remove(&name),
                };
                let flavor = Flavor::stack(&name, layers)?;
                Some((name, flavor))
            })
            .collect();
        ensure!(!flavors.is_empty(), NoFlavorsSnafu);
        Ok(flavors)
    }

    pub fn active(&self) -> Result<Option<String>, Error> {
        match fs::read_to_string(&self._places.active) {
            Ok(name) => Ok(Some(name.trim().to_owned())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Ok(None)
            }
            Err(error) => Err(error).context(ReadSnafu {
                path: &self._places.active,
            }),
        }
    }

    pub fn find(&self, name: &str) -> Result<Flavor, Error> {
        self.flavors()?.remove(name).context(UnknownSnafu { name })
    }

    pub fn current(&self) -> Result<Flavor, Error> {
        let name = self.active()?;
        self.find(name.as_deref().unwrap_or(FIRST))
    }

    pub fn next(&self) -> Result<Flavor, Error> {
        let active = self.active()?.unwrap_or_default();
        _after(self.flavors()?, &active)
    }

    pub fn add(&self, text: &str) -> Result<Flavor, Error> {
        let Source { address, name } = Source::parse(text)?;
        let target = self._places.personal.flavors.join(&name);
        let taken = target.exists()
            || self._places.shipped.flavors.join(&name).exists();
        ensure!(!taken, TakenSnafu { name });
        download::fetch(&address, &target)?;
        self.find(&name)
    }

    pub fn remove(
        &self,
        name: &str,
    ) -> Result<Option<Flavor>, Error> {
        let personal = places::folders(
            &self._places.personal.flavors,
        )
        .context(ReadSnafu {
            path: &self._places.personal.flavors,
        })?;
        let folder =
            personal.get(name).context(UnownedSnafu { name })?;
        let active = self.active()?.as_deref() == Some(name);
        _delete(folder)?;
        if !active {
            return Ok(None);
        }

        let mut left = self.flavors()?;
        let shipped = left.remove(name);
        shipped.map_or_else(|| _after(left, name), Ok).map(Some)
    }
}

fn _after(
    mut flavors: BTreeMap<String, Flavor>,
    name: &str,
) -> Result<Flavor, Error> {
    let next = flavors
        .range::<str, _>((Excluded(name), Unbounded))
        .next()
        .or_else(|| flavors.iter().next())
        .map(|(next, _)| next.clone())
        .context(NoFlavorsSnafu)?;
    flavors.remove(&next).context(NoFlavorsSnafu)
}

fn _delete(folder: &Path) -> Result<(), Error> {
    if folder.is_symlink() {
        fs::remove_file(folder)
    } else {
        fs::remove_dir_all(folder)
    }
    .context(DeleteSnafu { path: folder })
}
