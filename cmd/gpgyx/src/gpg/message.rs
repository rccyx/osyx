use super::{
    Cause, Error, Gpg, Invocation, Status, Stream,
    error::{
        PlaintextSnafu, ReadSnafu, ScratchSnafu, UnencryptedSnafu,
        UnsignedSnafu,
    },
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs::File,
    io::{Read, Seek},
    path::Path,
    process::{ChildStdin, Command, Stdio},
};

#[derive(Clone)]
pub enum Mode {
    Recipients(Vec<String>),
    Passphrase,
}

pub enum ModeHint {
    Recipients,
    Passphrase,
    Either,
}

pub enum Input<F> {
    File(File),
    Archive(F),
}

pub struct Decryption {
    pub source: File,
    pub output: Stdio,
}

pub struct Signing<'a> {
    pub source: &'a Path,
    pub output: File,
    pub signer: Option<&'a str>,
    pub clear: bool,
}

#[derive(Clone, Copy)]
pub struct Verification<'a> {
    pub signature: &'a Path,
    pub source: Option<&'a Path>,
}

pub struct Encrypt<'a, F> {
    pub mode: &'a Mode,
    pub source: Input<F>,
    pub output: File,
}

pub const ARCHIVE: &str = "gpgyx-directory-v1.tar";

// the packet listing is only scanned for two headers
const LISTING_LIMIT: u64 = 1024 * 1024;

const TRUST: [&str; 5] =
    ["ULTIMATE", "FULLY", "MARGINAL", "NEVER", "UNDEFINED"];

pub fn encrypt<F>(
    gpg: &Gpg<'_>,
    request: Encrypt<'_, F>,
) -> Result<(), Error>
where
    F: FnOnce(ChildStdin) -> Result<(), Cause> + Send,
{
    let Encrypt {
        mode,
        source,
        output,
    } = request;
    let Invocation {
        _command: mut command,
        _records: records,
    } = gpg._command()?;
    command.args(["--output", "-"]).stdout(output);
    _mode(&mut command, mode);
    let status = match source {
        Input::File(file) => {
            command.args(["--set-filename", ""]).stdin(file);
            gpg._run(Invocation {
                _command: command,
                _records: records,
            })?
        }
        Input::Archive(write) => {
            command.args(["--set-filename", ARCHIVE]);
            gpg._stream(Stream {
                _invocation: Invocation {
                    _command: command,
                    _records: records,
                },
                _input: Some(write),
            })?
        }
    };
    status.check()
}

// answers whether the payload is a gpgyx directory archive
pub fn decrypt(
    gpg: &Gpg<'_>,
    decryption: Decryption,
) -> Result<bool, Error> {
    let Decryption { source, output } = decryption;
    let Invocation {
        _command: mut command,
        _records: records,
    } = gpg._command()?;
    command
        .args(["--no-symkey-cache", "--output", "-", "--decrypt"])
        .stdin(source)
        .stdout(output);
    let status = gpg._run(Invocation {
        _command: command,
        _records: records,
    })?;
    status.check()?;
    ensure!(
        status.values("DECRYPTION_OKAY").next().is_some(),
        PlaintextSnafu
    );
    Ok(status
        .values("PLAINTEXT")
        .any(|value| value.splitn(3, ' ').nth(2) == Some(ARCHIVE)))
}

pub fn inspect(
    gpg: &Gpg<'_>,
    source: File,
) -> Result<ModeHint, Error> {
    let mut output = tempfile::tempfile().context(ScratchSnafu)?;
    let Invocation {
        _command: mut command,
        _records: records,
    } = gpg._command()?;
    command
        .args([
            "--pinentry-mode",
            "cancel",
            "--list-only",
            "--list-packets",
        ])
        .env("LC_ALL", "C")
        .stdin(source)
        .stdout(output.try_clone().context(ScratchSnafu)?);
    let status = gpg._run(Invocation {
        _command: command,
        _records: records,
    })?;
    output.rewind().context(ReadSnafu)?;
    let mut bytes = Vec::new();
    output
        .take(LISTING_LIMIT)
        .read_to_end(&mut bytes)
        .context(ReadSnafu)?;
    let text = String::from_utf8_lossy(&bytes);
    let packet = |header: &str| {
        text.lines().any(|line| line.starts_with(header))
    };
    let public = packet(":pubkey enc packet:");
    let symmetric = packet(":symkey enc packet:");
    match (public, symmetric) {
        (true, true) => Ok(ModeHint::Either),
        (true, false) => Ok(ModeHint::Recipients),
        (false, true) => Ok(ModeHint::Passphrase),
        (false, false) => {
            status.check()?;
            UnencryptedSnafu.fail()
        }
    }
}

pub fn sign(
    gpg: &Gpg<'_>,
    signing: Signing<'_>,
) -> Result<(), Error> {
    let Signing {
        source,
        output,
        signer,
        clear,
    } = signing;
    let Invocation {
        _command: mut command,
        _records: records,
    } = gpg._command()?;
    if let Some(signer) = signer {
        command.args(["--local-user", signer]);
    }
    let style = if clear {
        "--clearsign"
    } else {
        "--detach-sign"
    };
    command
        .args(["--output", "-", style, "--"])
        .arg(source)
        .stdout(output);
    gpg._run(Invocation {
        _command: command,
        _records: records,
    })?
    .check()
}

pub fn verify(
    gpg: &Gpg<'_>,
    verification: Verification<'_>,
) -> Result<String, Error> {
    let Verification { signature, source } = verification;
    let Invocation {
        _command: mut command,
        _records: records,
    } = gpg._command()?;
    command
        .args(["--verify", "--"])
        .arg(signature)
        .stdout(Stdio::null());
    if let Some(source) = source {
        command.arg(source);
    }
    let status = gpg._run(Invocation {
        _command: command,
        _records: records,
    })?;
    status.check()?;
    _signature(&status)
}

impl ModeHint {
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Recipients => "Recipient key required",
            Self::Passphrase => "Passphrase required",
            Self::Either => "Recipient key or passphrase",
        }
    }
}

fn _mode(command: &mut Command, mode: &Mode) {
    match mode {
        Mode::Passphrase => {
            command.args([
                "--symmetric",
                "--cipher-algo",
                "AES256",
                "--no-symkey-cache",
            ]);
        }
        Mode::Recipients(keys) => {
            command.args([
                "--encrypt",
                "--no-encrypt-to",
                "--no-default-recipient",
            ]);
            for key in keys {
                command.args(["--recipient", key]);
            }
        }
    }
}

fn _signature(status: &Status) -> Result<String, Error> {
    let fingerprint = status
        .values("VALIDSIG")
        .next()
        .and_then(|line| line.split(' ').next())
        .context(UnsignedSnafu)?;
    let trust = TRUST.into_iter().find(|level| {
        status.values(&format!("TRUST_{level}")).next().is_some()
    });
    let trust = trust.unwrap_or("UNKNOWN");
    Ok(format!("Valid signature {fingerprint} · trust {trust}"))
}
