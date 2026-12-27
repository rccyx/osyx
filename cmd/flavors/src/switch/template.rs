use super::error::{
    ClashSnafu, Error, NoFilesSnafu, ParseSnafu, ReadSnafu,
    RenderSnafu, TargetSnafu,
};
use crate::{
    notice,
    places::{self, Places},
};
use minijinja::{
    AutoEscape, Environment, UndefinedBehavior, Value,
    syntax::SyntaxConfig,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use toml::Table;

const LIST: &str = "template.toml";

pub struct Template {
    pub name: String,
    pub folder: PathBuf,
    _files: Vec<_File>,
}

struct _File {
    source: PathBuf,
    path: PathBuf,
}

pub struct Filled {
    pub path: PathBuf,
    pub text: String,
}

pub fn find(places: &Places) -> Result<Vec<Template>, Error> {
    let mut folders = _folders(&places.shipped.templates)?;
    folders.extend(_folders(&places.personal.templates)?);

    let mut owners = BTreeMap::new();
    let mut templates = Vec::new();
    for (name, folder) in folders {
        let files = match _listed(&folder) {
            Ok(files) => files,
            Err(error) => {
                skip(&name, &error);
                continue;
            }
        };
        for path in files.iter().map(|file| &file.path) {
            let first = owners.insert(path.clone(), name.clone());
            ensure!(
                first.is_none(),
                ClashSnafu {
                    path,
                    first: first.unwrap_or_default(),
                    second: name,
                }
            );
        }
        templates.push(Template {
            name,
            folder,
            _files: files,
        });
    }
    Ok(templates)
}

// one broken app never holds back the others
pub fn skip(name: &str, error: &Error) {
    notice::warn(&format!(
        "{name} is left as it is, {}",
        tui::error_chain(error)
    ));
}

impl Template {
    pub fn fill(&self, blanks: &Value) -> Result<Vec<Filled>, Error> {
        self._files
            .iter()
            .map(|_File { source, path }| {
                let text = fs::read_to_string(source)
                    .context(ReadSnafu { path: source })?;
                let text = _render(&text, blanks)
                    .context(RenderSnafu { path: source })?;
                Ok(Filled {
                    path: path.clone(),
                    text,
                })
            })
            .collect()
    }
}

fn _folders(
    directory: &Path,
) -> Result<BTreeMap<String, PathBuf>, Error> {
    places::folders(directory).context(ReadSnafu { path: directory })
}

fn _listed(folder: &Path) -> Result<Vec<_File>, Error> {
    let path = &folder.join(LIST);
    let text =
        fs::read_to_string(path).context(ReadSnafu { path })?;
    let list: Table =
        toml::from_str(&text).context(ParseSnafu { path })?;
    let files = list
        .get("files")
        .and_then(toml::Value::as_table)
        .context(NoFilesSnafu { path })?;

    let mut listed = Vec::new();
    for (name, target) in files {
        let target = target
            .as_str()
            .and_then(|target| target.strip_prefix("~/"))
            .context(TargetSnafu { name, path })?;
        let source = folder.join(name);
        if source.is_dir() {
            listed.extend(_inside(&source)?.into_iter().map(
                |file| _File {
                    source: source.join(&file),
                    path: Path::new(target).join(file),
                },
            ));
        } else {
            listed.push(_File {
                source,
                path: target.into(),
            });
        }
    }
    Ok(listed)
}

fn _inside(root: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut files = Vec::new();
    let mut folders = vec![root.to_owned()];
    while let Some(folder) = folders.pop() {
        let (inner, found): (Vec<_>, Vec<_>) = places::paths(&folder)
            .context(ReadSnafu { path: &folder })?
            .into_iter()
            .partition(|path| path.is_dir());
        folders.extend(inner);
        files.extend(found);
    }
    Ok(files
        .iter()
        .filter_map(|path| path.strip_prefix(root).ok())
        .map(Path::to_owned)
        .collect())
}

fn _render(
    text: &str,
    blanks: &Value,
) -> Result<String, minijinja::Error> {
    let mut environment = Environment::new();
    environment.set_debug(true);
    environment.set_undefined_behavior(UndefinedBehavior::Strict);
    environment.set_auto_escape_callback(|_| AutoEscape::None);
    environment.set_syntax(
        SyntaxConfig::builder()
            .keep_trailing_newline(true)
            .build()?,
    );
    environment.render_str(text, blanks.clone())
}
