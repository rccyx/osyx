use super::{
    error::{Error, ReadSnafu},
    template::Template,
};
use crate::{
    library::Flavor,
    notice,
    places::{self, Places},
};
use snafu::ResultExt;
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

// a stuck app gets this many seconds, then the next one goes
const LIMIT: &str = "5";

pub fn wallpaper(file: &Path) {
    if let Some(program) = _installed("wallpaper") {
        _run(_limited(&program).arg("set").arg(file));
    }
}

pub fn login(flavor: &Flavor) {
    let Some(program) = _installed("thyx") else {
        return;
    };
    // a flavor with no login design of its own gets cinder
    let picked = _limited(&program)
        .args(["pick", &flavor.name])
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if !picked {
        _run(_limited(&program).args(["pick", "cinder"]));
    }
}

pub fn apps(templates: &[Template], flavor: &Flavor) {
    for template in templates {
        let script = template.folder.join("reload");
        if _is_executable(&script) {
            _script(&script, flavor);
        }
    }
}

pub fn hooks(places: &Places, flavor: &Flavor) -> Result<(), Error> {
    let path = &places.hooks;
    let hooks = places::paths(path).context(ReadSnafu { path })?;
    for hook in hooks.iter().filter(|hook| _is_executable(hook)) {
        _script(hook, flavor);
    }
    Ok(())
}

fn _script(script: &Path, flavor: &Flavor) {
    _run(_limited(script).arg(&flavor.name).arg(&flavor.folder));
}

fn _limited(program: &Path) -> Command {
    let mut command = Command::new("timeout");
    command
        .args(["--kill-after=1", LIMIT])
        .arg(program)
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    command
}

fn _run(command: &mut Command) {
    let problem = match command.status() {
        Ok(status) if status.success() => return,
        Ok(status) => status.to_string(),
        Err(error) => error.to_string(),
    };
    let words: Vec<_> = command
        .get_args()
        .skip(2)
        .map(|word| word.to_string_lossy())
        .collect();
    notice::warn(&format!("{}: {problem}", words.join(" ")));
}

fn _installed(program: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .map(|folder| folder.join(program))
        .find(|path| _is_executable(path))
}

fn _is_executable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| {
        metadata.is_file()
            && metadata.permissions().mode() & 0o111 != 0
    })
}
