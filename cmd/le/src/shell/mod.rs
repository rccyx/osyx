mod error;

use crate::envfile::Selection;
use clap::ValueEnum;
use error::{JsonSnafu, WriteSnafu};
use snafu::ResultExt;
use std::{collections::BTreeMap, fmt::Write as _, io::Write};

pub use error::Error;

#[derive(Clone, Copy, ValueEnum)]
pub enum Format {
    Records,
    Json,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Shell {
    Sh,
    Bash,
    Zsh,
    Fish,
}

#[derive(Clone, Copy)]
pub struct Export<'a> {
    pub format: Format,
    pub selection: &'a Selection,
}

pub fn write(
    output: &mut impl Write,
    export: Export<'_>,
) -> Result<(), Error> {
    let Export { format, selection } = export;
    let summary = _summary(selection);
    match format {
        Format::Records => {
            let payload = _records(selection, &summary);
            output
                .write_all(payload.as_bytes())
                .context(WriteSnafu)?;
        }
        Format::Json => {
            let values: BTreeMap<_, _> = selection
                .bindings
                .iter()
                .map(|(name, binding)| (name, &binding.value))
                .collect();
            let payload = serde_json::json!({
                "summary": summary,
                "values": values,
            });
            serde_json::to_writer(&mut *output, &payload)
                .context(JsonSnafu)?;
        }
    }
    output.flush().context(WriteSnafu)
}

impl Shell {
    pub const fn script(self) -> &'static str {
        match self {
            Self::Sh | Self::Bash | Self::Zsh => {
                include_str!("../../shell/le.sh")
            }
            Self::Fish => include_str!("../../shell/le.fish"),
        }
    }
}

// octal escapes keep every value literal, the shell never evaluates it
fn _records(selection: &Selection, summary: &str) -> String {
    let mut payload = format!("LE2\n{summary}\n");
    // writing into a String can't fail
    for (name, binding) in &selection.bindings {
        let _written = write!(payload, "{name}=");
        for byte in binding.value.bytes() {
            let _written = write!(payload, "\\0{byte:03o}");
        }
        payload.push('\n');
    }
    payload
}

#[expect(
    clippy::unnecessary_debug_formatting,
    reason = "quote paths and escape control characters and invalid UTF-8"
)]
fn _summary(selection: &Selection) -> String {
    let files = selection
        .paths
        .iter()
        .map(|path| format!("{path:?}"))
        .collect::<Vec<_>>()
        .join(", ");
    let count = selection.bindings.len();
    let noun = if count == 1 { "variable" } else { "variables" };
    format!("le: loaded {count} {noun} from {files}")
}
