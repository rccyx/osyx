mod blanks;
mod error;
mod reload;
mod template;

pub use error::Error;

use crate::{library::Flavor, places::Places};
use error::{LockSnafu, WriteSnafu};
use snafu::ResultExt;
use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
};
use tempfile::NamedTempFile;

pub fn lock(places: &Places) -> Result<File, Error> {
    let folder = &places.state;
    fs::create_dir_all(folder)
        .context(WriteSnafu { path: folder })?;
    let path = folder.join("lock");
    let file =
        File::create(&path).context(WriteSnafu { path: &path })?;
    file.lock().context(LockSnafu { path })?;
    Ok(file)
}

pub fn apply(places: &Places, flavor: &Flavor) -> Result<(), Error> {
    let sections = template::read(&places.templates)?;
    let blanks = blanks::read(places, flavor);
    for section in &sections {
        let saved = section.fill(&blanks).and_then(|file| {
            _write(&places.home.join(file.path), &file.text)
        });
        if let Err(error) = saved {
            template::skip(section, &error);
        }
    }
    _write(&places.active, &format!("{}\n", flavor.name))?;

    if let Some(file) = flavor.wallpaper() {
        reload::wallpaper(&file);
    }
    reload::login(flavor);
    reload::hooks(places, flavor)
}

fn _write(path: &Path, text: &str) -> Result<(), Error> {
    _replace(path, text).context(WriteSnafu { path })
}

fn _replace(path: &Path, text: &str) -> io::Result<()> {
    let folder = path.parent().unwrap_or(path);
    fs::create_dir_all(folder)?;
    let mut staged = NamedTempFile::new_in(folder)?;
    staged.write_all(text.as_bytes())?;
    staged.persist(path)?;
    Ok(())
}
