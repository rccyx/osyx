use error::{EmptySnafu, OutsideSnafu, ReadSnafu};
use snafu::{ResultExt, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub use error::Error;

mod discover;
mod error;
mod tree;

pub struct Bundle {
    pub text: String,
    pub files: usize,
    pub skipped: Vec<PathBuf>,
}

struct Source {
    relative: PathBuf,
    text: String,
}

pub fn build(inputs: &[PathBuf]) -> Result<Bundle, Error> {
    let selection = discover::select(inputs)?;
    let mut sources = Vec::new();
    let mut skipped = Vec::new();
    for path in selection.files {
        let relative = path
            .strip_prefix(&selection.root)
            .context(OutsideSnafu { path: &path })?
            .to_path_buf();
        let bytes =
            fs::read(&path).context(ReadSnafu { path: &path })?;
        match String::from_utf8(bytes) {
            Ok(text) if !text.contains('\0') => {
                sources.push(Source { relative, text });
            }
            _ => skipped.push(relative),
        }
    }
    ensure!(
        !sources.is_empty(),
        EmptySnafu {
            skipped: skipped.len()
        }
    );
    Ok(Bundle {
        text: _format(&selection.root, &sources),
        files: sources.len(),
        skipped,
    })
}

// the boundary grows until no file contains a line that could be
// mistaken for it
fn _format(root: &Path, files: &[Source]) -> String {
    let mut boundary = "=====".to_string();
    while files.iter().any(|file| {
        file.text.lines().any(|line| line.starts_with(&boundary))
    }) {
        boundary.push('=');
    }
    let root =
        root.file_name().map_or_else(|| Path::new("."), Path::new);
    let blocks: String =
        files.iter().map(|file| _block(file, &boundary)).collect();
    format!(
        "SOURCE CONTEXT\nRoot: {}\n\
         Paths below are relative to this root.\n\nFILES\n{}{blocks}",
        crate::path::label(root),
        tree::render(files)
    )
}

fn _block(file: &Source, boundary: &str) -> String {
    let label = crate::path::label(&file.relative);
    let newline = if file.text.ends_with('\n') { "" } else { "\n" };
    format!(
        "\n{boundary} BEGIN FILE: {label} {boundary}\n{}{newline}\
         {boundary} END FILE: {label} {boundary}\n",
        file.text
    )
}
