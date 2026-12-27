use super::{
    error::{
        ColorSnafu, DownloadSnafu, Error, NoColorsSnafu, ParseSnafu,
        ReadSnafu, RunSnafu, WriteSnafu,
    },
    flavor::COLORS,
};
use crate::palette;
use snafu::{OptionExt, ResultExt, ensure};
use std::{fs, path::Path, process::Command};
use toml::Table;

// nothing else is copied, so a downloaded flavor can't bring anything that runs
const FILES: [&str; 8] = [
    COLORS,
    "texture.glsl",
    "login.conf",
    "background.jpg",
    "background.jpeg",
    "background.png",
    "background.webp",
    "background.mp4",
];

pub fn fetch(address: &str, target: &Path) -> Result<(), Error> {
    let parent = target.parent().unwrap_or(target);
    fs::create_dir_all(parent)
        .context(WriteSnafu { path: parent })?;
    let staging = tempfile::Builder::new()
        .prefix(".adding-")
        .tempdir_in(parent)
        .context(WriteSnafu { path: parent })?;
    let repo = staging.path().join("repo");
    let flavor = staging.path().join("flavor");
    _clone(address, &repo)?;
    _copy(&repo, &flavor)?;
    _check(&flavor.join(COLORS))?;
    fs::rename(&flavor, target).context(WriteSnafu { path: target })
}

fn _clone(address: &str, target: &Path) -> Result<(), Error> {
    let status = Command::new("git")
        .args(["clone", "--quiet", "--depth", "1", "--", address])
        .arg(target)
        .env("GIT_TERMINAL_PROMPT", "0")
        .status()
        .context(RunSnafu { program: "git" })?;
    ensure!(status.success(), DownloadSnafu { address });
    Ok(())
}

fn _copy(repo: &Path, flavor: &Path) -> Result<(), Error> {
    fs::create_dir(flavor).context(WriteSnafu { path: flavor })?;
    for file in FILES {
        let path = repo.join(file);
        let regular = fs::symlink_metadata(&path)
            .is_ok_and(|metadata| metadata.is_file());
        if regular {
            fs::copy(&path, flavor.join(file)).context(
                WriteSnafu {
                    path: flavor.join(file),
                },
            )?;
        }
    }
    Ok(())
}

fn _check(path: &Path) -> Result<(), Error> {
    ensure!(path.is_file(), NoColorsSnafu);
    let text =
        fs::read_to_string(path).context(ReadSnafu { path })?;
    let sections: Table =
        toml::from_str(&text).context(ParseSnafu { file: COLORS })?;
    for (section, colors) in &sections {
        let colors =
            colors.as_table().context(ColorSnafu { key: section })?;
        for (name, color) in colors {
            let valid = color
                .as_str()
                .is_some_and(|color| palette::rgb(color).is_some());
            let key = format!("{section}.{name}");
            ensure!(valid, ColorSnafu { key });
        }
    }
    Ok(())
}
