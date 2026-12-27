use super::{_location, Directory, Vlt};
use crate::error::{
    Error, InitializeSnafu, InputSnafu, KeysSnafu, OutputSnafu,
    Result, RuleSnafu,
};
use gpg_store::Key;
use snafu::{OptionExt, ResultExt, ensure};
use std::io::{self, IsTerminal, Write};

impl Vlt {
    pub fn initialize(requested: Option<&str>) -> Result<()> {
        let secrets = Directory::create_absolute(&_location()?)?;
        let vlt = Self::_attach(secrets);
        let chosen = _choose(&vlt, requested)?;
        vlt._ensure_root()?;
        gpg_store::initialize_recipient(
            &vlt._secrets.anchor(),
            chosen.as_deref(),
        )
        .context(InitializeSnafu {
            path: vlt._secrets.path.join(".gpg-id"),
        })?;
        writeln!(
            io::stdout().lock(),
            "vlt is ready at {}",
            vlt.root().display()
        )
        .context(OutputSnafu)
    }
}

fn _choose(
    vlt: &Vlt,
    requested: Option<&str>,
) -> Result<Option<String>> {
    if let Some(requested) = requested {
        return Ok(Some(requested.to_owned()));
    }
    match vlt._recipient() {
        Ok(_) => Ok(None),
        Err(Error::Uninitialized { .. }) => _select_key().map(Some),
        Err(error) => Err(error),
    }
}

fn _select_key() -> Result<String> {
    let keys: Vec<_> = gpg_store::keys()
        .context(KeysSnafu)?
        .into_iter()
        .filter(|key| key.usable)
        .collect();
    match keys.as_slice() {
        [] => RuleSnafu { message: "no usable GPG encryption key found. Import or create one, then run vlt init" }.fail(),
        [key] => Ok(key.fingerprint.clone()),
        keys => _prompt(keys),
    }
}

fn _prompt(keys: &[Key]) -> Result<String> {
    let input = io::stdin();
    ensure!(
        input.is_terminal(),
        RuleSnafu {
            message: "multiple GPG keys are available. Run vlt init --recipient FINGERPRINT",
        }
    );
    let mut output = io::stderr().lock();
    writeln!(output, "Choose the GPG key for vlt")
        .context(OutputSnafu)?;
    for (index, key) in keys.iter().enumerate() {
        let identity = tui::escape_control(&key.identity);
        writeln!(
            output,
            "{}. {}  {}",
            index.saturating_add(1),
            key.fingerprint,
            identity
        )
        .context(OutputSnafu)?;
    }
    write!(output, "Key number: ")
        .and_then(|()| output.flush())
        .context(OutputSnafu)?;
    let mut selection = String::new();
    input.read_line(&mut selection).context(InputSnafu)?;
    let key = selection.trim().parse::<usize>().ok()
        .and_then(|index| index.checked_sub(1))
        .and_then(|index| keys.get(index))
        .context(RuleSnafu { message: "choose one of the listed key numbers, or run vlt init --recipient FINGERPRINT" })?;
    Ok(key.fingerprint.clone())
}
