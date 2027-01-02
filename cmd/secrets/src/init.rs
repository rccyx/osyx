use crate::{
    error::{
        AnswerSnafu, ChoiceSnafu, CreateSnafu, GenerateSnafu,
        GeneratedSnafu, KeysSnafu, MissingKeySnafu,
        NeedTerminalSnafu, PrintSnafu, Result, StoreSnafu,
    },
    git::Git,
};
use gpg_store::{Key, StoreError};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    env,
    fs::DirBuilder,
    io::{self, ErrorKind, IsTerminal, Write},
    os::unix::fs::DirBuilderExt,
    path::Path,
    process::Command,
};

const PRIVATE: u32 = 0o700;

pub fn run(root: &Path, recipient: Option<&str>) -> Result<()> {
    _folder(root)?;
    if _initialized(root)? {
        Git::init(root)?;
        return _announce(root);
    }
    let key = _key(recipient)?;
    gpg_store::initialize_recipient(root, Some(&key))
        .context(StoreSnafu)?;
    Git::init(root)?;
    _announce(root)
}

fn _folder(root: &Path) -> Result<()> {
    match DirBuilder::new().recursive(true).mode(PRIVATE).create(root)
    {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            Ok(())
        }
        created => created.context(CreateSnafu { path: root }),
    }
}

fn _initialized(root: &Path) -> Result<bool> {
    match gpg_store::read_recipient(root) {
        Ok(_) => Ok(true),
        Err(StoreError::NotInitialized { .. }) => Ok(false),
        Err(source) => Err(source).context(StoreSnafu),
    }
}

fn _key(requested: Option<&str>) -> Result<String> {
    if let Some(requested) = requested {
        return gpg_store::check_recipient(requested)
            .context(StoreSnafu);
    }
    let keys: Vec<_> = gpg_store::keys()
        .context(KeysSnafu)?
        .into_iter()
        .filter(|key| key.usable)
        .collect();
    match keys.as_slice() {
        [] => _generate(),
        [key] => Ok(key.fingerprint.clone()),
        keys => _pick(keys),
    }
}

fn _generate() -> Result<String> {
    let before: Vec<_> = gpg_store::keys()
        .context(KeysSnafu)?
        .into_iter()
        .map(|key| key.fingerprint)
        .collect();
    let identity = _identity();
    let status = Command::new("gpg")
        .args([
            "--quick-generate-key",
            &identity,
            "default",
            "default",
            "never",
        ])
        .status()
        .context(GenerateSnafu)?;
    ensure!(status.success(), GeneratedSnafu);
    let created = gpg_store::keys().context(KeysSnafu)?;
    created
        .into_iter()
        .find(|key| key.usable && !before.contains(&key.fingerprint))
        .map(|key| key.fingerprint)
        .ok_or_else(|| MissingKeySnafu.build())
}

fn _identity() -> String {
    let user = env::var("USER")
        .or_else(|_| env::var("LOGNAME"))
        .unwrap_or_else(|_| "vault".into());
    let user: String = user
        .chars()
        .filter(|ch| {
            ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_'
        })
        .collect();
    let user = if user.is_empty() {
        "vault".into()
    } else {
        user
    };
    format!("OSyx Vault <{user}@localhost>")
}

fn _pick(keys: &[Key]) -> Result<String> {
    ensure!(io::stdin().is_terminal(), NeedTerminalSnafu);
    let mut stdout = io::stdout();
    writeln!(stdout, "Choose the GPG key for the vault")
        .context(PrintSnafu)?;
    for (index, key) in keys.iter().enumerate() {
        let identity = tui::escape_control(&key.identity);
        writeln!(
            stdout,
            "{}. {}  {}",
            index.saturating_add(1),
            key.fingerprint,
            identity
        )
        .context(PrintSnafu)?;
    }
    write!(stdout, "Key number: ")
        .and_then(|()| stdout.flush())
        .context(PrintSnafu)?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).context(AnswerSnafu)?;
    let key = answer
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|index| index.checked_sub(1))
        .and_then(|index| keys.get(index))
        .context(ChoiceSnafu)?;
    Ok(key.fingerprint.clone())
}

fn _announce(root: &Path) -> Result<()> {
    let mut stdout = io::stdout();
    writeln!(
        stdout,
        "The vault is ready at {}.\nA Git remote can be added \
         later.\nTo use a different key later, run secrets migrate.",
        root.display()
    )
    .context(PrintSnafu)
}
