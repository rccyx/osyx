use super::fixture::{Checked, Fixture, Outcome};
use nix::{
    fcntl::{FcntlArg, OFlag, fcntl},
    pty::{Winsize, openpty},
};
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::Path,
    process::{Child, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

struct Terminal {
    _pty: File,
    _child: Child,
}

const LIMIT: Duration = Duration::from_secs(5);

const NAP: Duration = Duration::from_millis(10);

#[test]
fn terminal_confirms_folder_replacement_in_both_directions() -> Outcome
{
    let fixture = Fixture::new()?;
    fixture.default_key()?;
    let work = fixture.path().join("work");
    let folder = work.join(".github");
    let encrypted = work.join(".github.tar.gpg");
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("payload"), b"terminal backup")?;

    let mut terminal = Terminal::_open(&fixture, &work)?;
    terminal._wait(_files_visible)?;
    terminal._send(b"e\r\r")?;
    terminal._wait(|_| encrypted.is_file() && !folder.exists())?;
    terminal._quit()?;

    let mut terminal = Terminal::_open(&fixture, &work)?;
    terminal._wait(_files_visible)?;
    terminal._send(b"d\r")?;
    terminal._wait(|_| folder.is_dir() && !encrypted.exists())?;
    terminal._quit()?;
    assert_eq!(fs::read(folder.join("payload"))?, b"terminal backup");
    Ok(())
}

#[test]
fn fuzzy_search_selects_a_nested_file_for_encryption() -> Outcome {
    let fixture = Fixture::new()?;
    fixture.default_key()?;
    let work = fixture.path().join("work");
    let folder = work.join(".archive/quarterly");
    fs::create_dir_all(&folder)?;
    let report = folder.join("payment-cache.txt");
    let encrypted = folder.join("payment-cache.txt.gpg");
    let other = work.join("unrelated.txt");
    fs::write(&report, b"payments")?;
    fs::write(&other, b"unrelated")?;

    let mut terminal = Terminal::_open(&fixture, &work)?;
    terminal._wait(_files_visible)?;
    terminal._send(b"/qtr/pymc")?;
    terminal._wait(|output| {
        _contains(output, b"quarterly/payment-cache.txt")
    })?;
    terminal._send(b"\re\r\r")?;
    terminal._wait(|_| encrypted.is_file() && !report.exists())?;
    terminal._quit()?;
    assert!(other.is_file());
    Ok(())
}

fn _files_visible(output: &[u8]) -> bool {
    _contains(output, b" Files ")
}

fn _contains(output: &[u8], text: &[u8]) -> bool {
    output.windows(text.len()).any(|window| window == text)
}

impl Terminal {
    fn _open(fixture: &Fixture, path: &Path) -> Checked<Self> {
        let pair = openpty(
            Some(&Winsize {
                ws_row: 28,
                ws_col: 110,
                ws_xpixel: 0,
                ws_ypixel: 0,
            }),
            None,
        )?;
        let slave = File::from(pair.slave);
        let pty = File::from(pair.master);
        fcntl(&pty, FcntlArg::F_SETFL(OFlag::O_NONBLOCK))?;
        let child = fixture
            .command(env!("CARGO_BIN_EXE_gpgyx"))
            .current_dir(path)
            .env("TERM", "xterm-256color")
            .stdin(Stdio::from(slave.try_clone()?))
            .stdout(Stdio::from(slave.try_clone()?))
            .stderr(Stdio::from(slave))
            .spawn()?;
        Ok(Self {
            _pty: pty,
            _child: child,
        })
    }

    fn _wait(&mut self, ready: impl Fn(&[u8]) -> bool) -> Outcome {
        let started = Instant::now();
        let mut output = Vec::new();
        while !ready(&output) && started.elapsed() < LIMIT {
            _read(&mut self._pty, &mut output)?;
        }
        if ready(&output) {
            return Ok(());
        }
        let screen = String::from_utf8_lossy(&output);
        Err(format!(
            "terminal failed to reach the expected state: {}",
            screen.escape_debug()
        )
        .into())
    }

    fn _send(&mut self, bytes: &[u8]) -> Outcome {
        self._pty.write_all(bytes)?;
        Ok(())
    }

    fn _quit(&mut self) -> Outcome {
        self._send(b"q")?;
        let status = _exit(&mut self._child)?;
        if status.success() {
            return Ok(());
        }
        Err(format!("terminal exited with {status}").into())
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        // best effort, a stuck child mustn't outlive the failing test
        if matches!(self._child.try_wait(), Ok(None)) {
            let _killed = self._child.kill();
            let _reaped = self._child.wait();
        }
    }
}

// one nonblocking read, an empty pty just naps briefly
fn _read(pty: &mut File, output: &mut Vec<u8>) -> Outcome {
    let mut buffer = [0_u8; 8192];
    match pty.read(&mut buffer) {
        Ok(size) => {
            output.extend_from_slice(
                buffer.get(..size).unwrap_or_default(),
            );
        }
        Err(error) if error.kind() == ErrorKind::WouldBlock => {
            thread::sleep(NAP);
        }
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

fn _exit(child: &mut Child) -> Checked<ExitStatus> {
    let started = Instant::now();
    while started.elapsed() < LIMIT {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        thread::sleep(NAP);
    }
    Err("terminal did not exit".into())
}
