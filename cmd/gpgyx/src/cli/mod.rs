use crate::{
    browser,
    config::Config,
    files::{self, Job, Restore},
    gpg::{self, Credentials, Gpg, Mode},
};
use args::{
    Action, Args, ConfigAction, Decryption, DefaultKey, Encryption,
    KeyAction, Signing,
};
use clap::Parser;
use error::{
    ConfirmSnafu, CredentialsSnafu, PrintSnafu, SignalsSnafu,
    StdoutSnafu, UnapprovedSnafu, UnconfiguredSnafu,
};
use signal_hook::consts::{SIGINT, SIGTERM};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fmt::Display,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, atomic::AtomicBool},
};

pub use error::{Error, Failure};

mod args;
mod error;

struct Paths<'a, T> {
    _items: &'a [T],
    _path: fn(&T) -> &Path,
}

pub fn run() -> Result<(), Error> {
    let args = Args::parse();
    let Some(action) = args.action else {
        ensure!(
            !args.no_prompt && args.passphrase_fd.is_none(),
            CredentialsSnafu
        );
        return Ok(browser::run()?);
    };
    let cancel = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM] {
        signal_hook::flag::register(signal, Arc::clone(&cancel))
            .context(SignalsSnafu)?;
    }
    let gpg = Gpg::new(
        Credentials {
            no_prompt: args.no_prompt,
            passphrase_fd: args.passphrase_fd,
        },
        &cancel,
    );
    _execute(&gpg, action)
}

fn _execute(gpg: &Gpg<'_>, action: Action) -> Result<(), Error> {
    match action {
        Action::Encrypt(encryption) => _encrypt(gpg, encryption),
        Action::Decrypt(decryption) => _decrypt(gpg, decryption),
        Action::Sign(signing) => _sign(gpg, signing),
        Action::Inspect { path } => {
            _line(files::inspect(gpg, &path)?)
        }
        Action::Verify(verification) => _line(files::verify(
            gpg,
            files::Verification {
                signature: &verification.signature,
                source: verification.file.as_deref(),
            },
        )?),
        Action::Keys {
            action: KeyAction::List,
        } => {
            for key in gpg::list(gpg)? {
                _line(key.description())?;
            }
            Ok(())
        }
        Action::Config {
            action: ConfigAction::DefaultKey(request),
        } => _default_key(gpg, request),
    }
}

fn _encrypt(
    gpg: &Gpg<'_>,
    encryption: Encryption,
) -> Result<(), Error> {
    let mode = _mode(gpg, &encryption)?;
    let Encryption { yes, paths, .. } = encryption;
    let jobs = files::plan(&paths)?;
    let access = match &mode {
        Mode::Passphrase => "File passphrase".into(),
        Mode::Recipients(keys) => keys.join(", "),
    };
    writeln!(io::stderr().lock(), "Can open output: {access}")
        .context(PrintSnafu)?;
    let here = Path::new("");
    _approve(
        yes,
        jobs.iter().map(|job| {
            let source = files::label(&job.source, here);
            format!("{source} → {}", files::label(&job.output, here))
        }),
    )?;
    let paths = Paths {
        _items: &jobs,
        _path: |job: &Job| job.source.as_path(),
    };
    _paths(&paths, |job| {
        files::encrypt(gpg, files::Encryption { job, mode: &mode })?;
        Ok(job.output.clone())
    })
}

// without --to the saved default key decides who can open the output
fn _mode(
    gpg: &Gpg<'_>,
    encryption: &Encryption,
) -> Result<Mode, Error> {
    if encryption.passphrase {
        return Ok(Mode::Passphrase);
    }
    let keys = gpg::list(gpg)?;
    if encryption.to.is_empty() {
        let key =
            Config::load()?.key(&keys)?.context(UnconfiguredSnafu)?;
        return Ok(Mode::Recipients(vec![key.fingerprint]));
    }
    let selected = encryption
        .to
        .iter()
        .map(|fingerprint| {
            let recipient = gpg::Recipient {
                fingerprint,
                local: false,
            };
            gpg::recipient(&keys, recipient)
                .map(|key| key.fingerprint)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Mode::Recipients(selected))
}

fn _decrypt(
    gpg: &Gpg<'_>,
    decryption: Decryption,
) -> Result<(), Error> {
    let Decryption { stdout, yes, paths } = decryption;
    if stdout {
        let [path] = paths.as_slice() else {
            return StdoutSnafu.fail();
        };
        return Ok(files::decrypt_stdout(gpg, path)?);
    }
    let jobs = paths
        .iter()
        .map(|path| Restore::plan(path))
        .collect::<Result<Vec<_>, _>>()?;
    _approve(
        yes,
        jobs.iter().map(|job| job.describe(Path::new(""))),
    )?;
    let paths = Paths {
        _items: &jobs,
        _path: |job: &Restore| job.source.as_path(),
    };
    _paths(&paths, |job| files::decrypt(gpg, job))
}

fn _sign(gpg: &Gpg<'_>, signing: Signing) -> Result<(), Error> {
    let Signing { key, clear, paths } = signing;
    let key = match key.as_deref() {
        Some(fingerprint) => {
            Some(gpg::signer(&gpg::list(gpg)?, fingerprint)?)
        }
        None => None,
    };
    let signer = key.as_ref().map(|key| key.fingerprint.as_str());
    let items = Paths {
        _items: &paths,
        _path: PathBuf::as_path,
    };
    _paths(&items, |path| {
        files::sign(
            gpg,
            files::Signing {
                path,
                signer,
                clear,
            },
        )
    })
}

fn _default_key(
    gpg: &Gpg<'_>,
    request: DefaultKey,
) -> Result<(), Error> {
    let DefaultKey { fingerprint, yes } = request;
    let Some(fingerprint) = fingerprint else {
        let config = Config::load()?;
        return _line(
            config.default_key.as_deref().unwrap_or("No default key"),
        );
    };
    ensure!(yes, ConfirmSnafu);
    let key = gpg::recipient(
        &gpg::list(gpg)?,
        gpg::Recipient {
            fingerprint: &fingerprint,
            local: true,
        },
    )?;
    Config::save(&key)?;
    _line(key.label())
}

// one failing input doesn't stop the rest, every failure is reported
fn _paths<T>(
    paths: &Paths<'_, T>,
    apply: impl Fn(&T) -> Result<PathBuf, files::Error>,
) -> Result<(), Error> {
    let Paths {
        _items: items,
        _path: path,
    } = *paths;
    let mut failures = Vec::new();
    for item in items {
        match apply(item) {
            Ok(output) => _line(output.display())?,
            Err(source) => failures.push(Failure {
                path: path(item).to_path_buf(),
                source,
            }),
        }
    }
    if failures.is_empty() {
        return Ok(());
    }
    Err(Error::Batch { failures })
}

fn _approve(
    yes: bool,
    lines: impl Iterator<Item = String>,
) -> Result<(), Error> {
    let mut output = io::stderr().lock();
    writeln!(output, "Replace sources after successful publication")
        .context(PrintSnafu)?;
    for line in lines {
        writeln!(output, "  {line}").context(PrintSnafu)?;
    }
    ensure!(yes, UnapprovedSnafu);
    Ok(())
}

fn _line(value: impl Display) -> Result<(), Error> {
    writeln!(io::stdout().lock(), "{value}").context(PrintSnafu)
}
