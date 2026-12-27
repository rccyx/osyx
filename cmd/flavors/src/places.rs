use std::{
    collections::BTreeMap,
    env, fs, io,
    path::{Path, PathBuf},
};

pub struct Theming {
    pub flavors: PathBuf,
    pub templates: PathBuf,
}

pub struct Places {
    pub home: PathBuf,
    pub shipped: Theming,
    pub personal: Theming,
    pub hooks: PathBuf,
    pub state: PathBuf,
    pub active: PathBuf,
}

impl Theming {
    fn _new(root: &Path) -> Self {
        Self {
            flavors: root.join("flavors"),
            templates: root.join("templates"),
        }
    }
}

impl Places {
    pub fn new(home: PathBuf) -> Self {
        let personal = env::var_os("XDG_CONFIG_HOME")
            .filter(|path| !path.is_empty())
            .map_or_else(|| home.join(".config"), PathBuf::from)
            .join("osyx/theming");
        let state = home.join(".local/state/osyx/theming");
        Self {
            shipped: Theming::_new(
                &home.join(".local/share/osyx/theming"),
            ),
            personal: Theming::_new(&personal),
            hooks: personal.join("hooks"),
            active: state.join("active"),
            state,
            home,
        }
    }
}

pub fn paths(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(directory) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Vec::new());
        }
        entries => entries?,
    };
    let mut paths = entries
        .map(|entry| Ok(entry?.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.sort_unstable();
    Ok(paths)
}

pub fn folders(
    directory: &Path,
) -> io::Result<BTreeMap<String, PathBuf>> {
    let folders = paths(directory)?.into_iter().filter_map(|path| {
        let name = path.file_name()?.to_str()?.to_owned();
        let visible = !name.starts_with('.')
            && !name.contains(char::is_control)
            && path.is_dir();
        visible.then_some((name, path))
    });
    Ok(folders.collect())
}
