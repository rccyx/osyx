use snafu::{OptionExt, ResultExt, Snafu, ensure};
use std::{
    fs::File,
    io::{self, IsTerminal, Read, Write},
    path::Path,
    process::{
        Child, ChildStderr, ChildStdout, Command, ExitStatus, Stdio,
    },
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};
use zeroize::Zeroizing;

pub struct FileEncryption<'a> {
    pub source: File,
    pub destination: File,
    pub cancel: &'a AtomicBool,
}

pub struct Plaintext<'a, W> {
    pub output: &'a mut W,
    pub cancel: &'a AtomicBool,
}

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("can't start gpg"))]
    Spawn { source: io::Error },

    #[snafu(display("gpg {stream} isn't piped"))]
    Pipe { stream: &'static str },

    #[snafu(display("can't wait for gpg"))]
    Wait { source: io::Error },

    #[snafu(display("can't pass data to gpg"))]
    Feed { source: io::Error },

    #[snafu(display("can't write decrypted data"))]
    Output { source: io::Error },

    #[snafu(display("can't read gpg diagnostics"))]
    Diagnostics { source: io::Error },

    #[snafu(display("gpg {worker} thread panicked"))]
    Panicked { worker: &'static str },

    #[snafu(display("gpg failed ({status}): {stderr}"))]
    Failed { status: ExitStatus, stderr: String },

    #[snafu(display("gpg operation cancelled"))]
    Cancelled,
}

enum Transfer {
    Complete,
    Cancelled,
}

const CHECK_INTERVAL: Duration = Duration::from_millis(15);

const CHUNK: usize = 8192;

pub fn encrypt(
    recipient: &str,
    input: &[u8],
) -> Result<Vec<u8>, Error> {
    let mut sealed = _feed(_encrypt_command(recipient), input)?;
    Ok(std::mem::take(&mut *sealed))
}

pub fn decrypt_bytes(
    input: &[u8],
) -> Result<Zeroizing<Vec<u8>>, Error> {
    _feed(_decrypt_command(), input)
}

pub fn decrypt(path: &Path) -> Result<Zeroizing<Vec<u8>>, Error> {
    _decrypt(_decrypt_command().arg(path))
}

// fails instead of opening pinentry, so it only works with a passphrase
// gpg-agent already holds or a key without one
pub fn decrypt_cached(
    path: &Path,
) -> Result<Zeroizing<Vec<u8>>, Error> {
    _decrypt(
        _decrypt_command()
            .args(["--pinentry-mode", "error"])
            .arg(path),
    )
}

fn _feed(
    mut command: Command,
    input: &[u8],
) -> Result<Zeroizing<Vec<u8>>, Error> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context(SpawnSnafu)?;
    let mut stdin =
        child.stdin.take().context(PipeSnafu { stream: "stdin" })?;
    let (output, written) = thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(input));
        (child.wait_with_output(), writer.join())
    });
    let output = output.context(WaitSnafu)?;
    let stdout = Zeroizing::new(output.stdout);
    // a gpg failure closes stdin early, so it explains a failed write
    _succeeded(output.status, &output.stderr)?;
    written
        .map_err(|_| PanickedSnafu { worker: "input" }.build())?
        .context(FeedSnafu)?;
    Ok(stdout)
}

fn _decrypt(
    command: &mut Command,
) -> Result<Zeroizing<Vec<u8>>, Error> {
    let mut output = command.output().context(SpawnSnafu)?;
    let plaintext =
        Zeroizing::new(std::mem::take(&mut output.stdout));
    _succeeded(output.status, &output.stderr)?;
    Ok(plaintext)
}

pub fn encrypt_file(
    recipient: &str,
    encryption: FileEncryption<'_>,
) -> Result<(), Error> {
    let FileEncryption {
        source,
        destination,
        cancel,
    } = encryption;
    let mut command = _encrypt_command(recipient);
    command.stdin(source).stdout(destination);
    _stream(
        command,
        Plaintext {
            output: &mut io::sink(),
            cancel,
        },
    )
}

pub fn decrypt_into(
    source: File,
    plaintext: Plaintext<'_, impl Write + Send>,
) -> Result<(), Error> {
    _stream(_stream_decrypt_command(source), plaintext)
}

pub fn decrypt_cached_into(
    source: File,
    plaintext: Plaintext<'_, impl Write + Send>,
) -> Result<(), Error> {
    let mut command = _stream_decrypt_command(source);
    command.args(["--pinentry-mode", "error"]);
    _stream(command, plaintext)
}

fn _stream_decrypt_command(source: File) -> Command {
    let mut command = _decrypt_command();
    command.stdin(source).stdout(Stdio::piped());
    command
}

fn _stream(
    mut command: Command,
    plaintext: Plaintext<'_, impl Write + Send>,
) -> Result<(), Error> {
    let cancel = plaintext.cancel;
    ensure!(!cancel.load(Ordering::Relaxed), CancelledSnafu);
    let mut child =
        command.stderr(Stdio::piped()).spawn().context(SpawnSnafu)?;
    let stdout = child.stdout.take();
    let stderr = child
        .stderr
        .take()
        .context(PipeSnafu { stream: "stderr" })?;
    let (status, diagnostics, transfer) = thread::scope(|scope| {
        let diagnostics = scope.spawn(move || _drain(stderr));
        let transfer =
            scope.spawn(move || _transfer(stdout, plaintext));
        (
            _wait(&mut child, cancel),
            diagnostics.join(),
            transfer.join(),
        )
    });
    let status = status?;
    let diagnostics = diagnostics
        .map_err(|_| PanickedSnafu { worker: "stderr" }.build())?
        .context(DiagnosticsSnafu)?;
    let transfer = transfer
        .map_err(|_| PanickedSnafu { worker: "output" }.build())?
        .context(OutputSnafu)?;
    _succeeded(status, &diagnostics)?;
    match transfer {
        Transfer::Complete => Ok(()),
        Transfer::Cancelled => CancelledSnafu.fail(),
    }
}

fn _succeeded(
    status: ExitStatus,
    stderr: &[u8],
) -> Result<(), Error> {
    ensure!(
        status.success(),
        FailedSnafu {
            status,
            stderr: String::from_utf8_lossy(stderr).trim(),
        }
    );
    Ok(())
}

fn _wait(
    child: &mut Child,
    cancel: &AtomicBool,
) -> Result<ExitStatus, Error> {
    loop {
        if let Some(status) = child.try_wait().context(WaitSnafu)? {
            return Ok(status);
        }
        if cancel.load(Ordering::Relaxed) {
            return _kill(child);
        }
        thread::sleep(CHECK_INTERVAL);
    }
}

fn _kill(child: &mut Child) -> Result<ExitStatus, Error> {
    // kill only fails when gpg already exited, and wait reaps it either way
    let _killed = child.kill();
    child.wait().context(WaitSnafu)?;
    CancelledSnafu.fail()
}

fn _drain(mut stderr: ChildStderr) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    stderr.read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn _transfer(
    stdout: Option<ChildStdout>,
    plaintext: Plaintext<'_, impl Write>,
) -> io::Result<Transfer> {
    stdout.map_or(Ok(Transfer::Complete), |mut stdout| {
        _copy(&mut stdout, plaintext)
    })
}

fn _copy(
    source: &mut impl Read,
    plaintext: Plaintext<'_, impl Write>,
) -> io::Result<Transfer> {
    let Plaintext { output, cancel } = plaintext;
    let mut buffer = Zeroizing::new([0_u8; CHUNK]);
    while !cancel.load(Ordering::Relaxed) {
        let read = source.read(buffer.as_mut_slice())?;
        let Some(chunk) = buffer.get(..read) else {
            return Err(io::ErrorKind::InvalidData.into());
        };
        if chunk.is_empty() {
            return Ok(Transfer::Complete);
        }
        output.write_all(chunk)?;
    }
    Ok(Transfer::Cancelled)
}

fn _encrypt_command(recipient: &str) -> Command {
    let mut command = _command();
    command.args([
        "--batch",
        "--trust-model",
        "always",
        "--encrypt",
        "--no-encrypt-to",
        "--recipient",
        recipient,
        "--output",
        "-",
    ]);
    command
}

fn _decrypt_command() -> Command {
    let mut command = _command();
    command.args(["--batch", "--decrypt", "--output", "-"]);
    command
}

fn _command() -> Command {
    let mut command = Command::new("gpg");
    if std::env::var_os("GPG_TTY").is_none()
        && io::stdin().is_terminal()
        && let Ok(tty) = std::fs::read_link("/proc/self/fd/0")
    {
        command.env("GPG_TTY", tty);
    }
    command
}
