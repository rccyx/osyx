use crate::MAX_CONFIG;
use nix::sys::termios::{
    LocalFlags, SetArg, Termios, tcgetattr, tcsetattr,
};
use snafu::{ResultExt, Snafu};
use std::{
    fs::File,
    io::{self, IsTerminal, Read, Write},
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;

pub enum Source {
    File(PathBuf),
    Stdin,
    Pasted(Zeroizing<Vec<u8>>),
}

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("can't read configuration {}", path.display()))]
    File { path: PathBuf, source: io::Error },

    #[snafu(display("can't read configuration from stdin"))]
    Stdin { source: io::Error },

    #[snafu(display(
        "can't hide the pasted configuration on the terminal"
    ))]
    Echo { source: nix::Error },
}

struct NoEcho(Termios);

// one byte past the limit lets validation report an oversized config
// without reading an unbounded stream
pub const READ_LIMIT: u64 = MAX_CONFIG as u64 + 1;

pub fn read(source: Source) -> Result<Zeroizing<Vec<u8>>, Error> {
    match source {
        Source::File(path) => _file(&path),
        Source::Stdin => _stdin(),
        Source::Pasted(config) => Ok(config),
    }
}

impl NoEcho {
    fn engage() -> Result<Option<Self>, Error> {
        let stdin = io::stdin();
        if !stdin.is_terminal() {
            return Ok(None);
        }
        let original = tcgetattr(&stdin).context(EchoSnafu)?;
        let mut hidden = original.clone();
        hidden.local_flags.remove(LocalFlags::ECHO);
        tcsetattr(&stdin, SetArg::TCSANOW, &hidden)
            .context(EchoSnafu)?;
        Ok(Some(Self(original)))
    }
}

impl Drop for NoEcho {
    fn drop(&mut self) {
        // drop can't report, the shell resets echo on its next prompt
        let _ = tcsetattr(io::stdin(), SetArg::TCSANOW, &self.0);
        let _ = writeln!(io::stderr());
    }
}

fn _file(path: &Path) -> Result<Zeroizing<Vec<u8>>, Error> {
    let mut config = Zeroizing::new(Vec::new());
    File::open(path)
        .and_then(|file| {
            file.take(READ_LIMIT).read_to_end(&mut config)
        })
        .context(FileSnafu { path })?;
    Ok(config)
}

fn _stdin() -> Result<Zeroizing<Vec<u8>>, Error> {
    let hidden = NoEcho::engage()?;
    if hidden.is_some() {
        // the config carries a private key, so it isn't echoed back
        writeln!(
            io::stderr(),
            "paste the WireGuard config, then Ctrl+D"
        )
        .context(StdinSnafu)?;
    }
    let mut config = Zeroizing::new(Vec::new());
    io::stdin()
        .take(READ_LIMIT)
        .read_to_end(&mut config)
        .context(StdinSnafu)?;
    drop(hidden);
    Ok(config)
}
