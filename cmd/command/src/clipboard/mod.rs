use error::{
    ExecutableSnafu, OpenSnafu, OwnerSnafu, ReadySnafu, ReplySnafu,
    SendSnafu, ServeSnafu, SpawnSnafu, StreamSnafu,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    env,
    io::{self, BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
};
use wl_clipboard_rs::copy::{MimeType, Options, Source};

pub use error::Error;

mod error;

const READY: &str = "ready\n";

// Wayland drops a selection when its owner exits, so a child process
// keeps serving it after this one returns
pub fn copy(text: &str) -> Result<(), Error> {
    let executable = env::current_exe().context(ExecutableSnafu)?;
    let mut child = Command::new(executable)
        .arg("--serve-clipboard")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context(SpawnSnafu)?;
    let handed = _hand_over(&mut child, text);
    if handed.is_err() {
        let _killed = child.kill();
        let _reaped = child.wait();
    }
    handed
}

pub fn serve() -> Result<(), Error> {
    let mut options = Options::new();
    options.foreground(true);
    let clipboard = options
        .prepare_copy(Source::StdIn, MimeType::Text)
        .context(OpenSnafu)?;
    let mut stdout = io::stdout();
    stdout
        .write_all(READY.as_bytes())
        .and_then(|()| stdout.flush())
        .context(ReadySnafu)?;
    clipboard.serve().context(ServeSnafu)
}

fn _hand_over(child: &mut Child, text: &str) -> Result<(), Error> {
    child
        .stdin
        .take()
        .context(StreamSnafu { stream: "stdin" })?
        .write_all(text.as_bytes())
        .context(SendSnafu)?;
    let stdout = child
        .stdout
        .take()
        .context(StreamSnafu { stream: "stdout" })?;
    let mut reply = String::new();
    BufReader::new(stdout)
        .read_line(&mut reply)
        .context(ReplySnafu)?;
    ensure!(reply == READY, OwnerSnafu);
    Ok(())
}
