use nix::poll::{PollFd, PollFlags, poll};
use std::os::fd::AsFd;
use std::{
    fs::File,
    io::{self, Read, Write},
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) struct Escape<'a> {
    pub tmux: bool,
    pub sequence: &'a str,
}

const QUERY: &str = "\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\";

const RESPONSE: &[u8] = b"\x1b_Gi=31;OK\x1b\\";

const TIMEOUT: Duration = Duration::from_millis(125);

pub(super) fn supported(tmux: bool) -> bool {
    _query(tmux).unwrap_or(false)
}

pub(super) fn write(
    mut output: impl Write,
    escape: Escape<'_>,
) -> io::Result<()> {
    let Escape { tmux, sequence } = escape;
    if tmux {
        write!(
            output,
            "\x1bPtmux;{}\x1b\\",
            sequence.replace('\x1b', "\x1b\x1b")
        )?;
    } else {
        output.write_all(sequence.as_bytes())?;
    }
    output.flush()
}

fn _query(tmux: bool) -> io::Result<bool> {
    let mut tty =
        File::options().read(true).write(true).open("/dev/tty")?;
    write(
        &mut tty,
        Escape {
            tmux,
            sequence: QUERY,
        },
    )?;
    let start = Instant::now();
    let mut response = Vec::new();
    while let Some(remaining) = TIMEOUT.checked_sub(start.elapsed()) {
        let millis = u16::try_from(remaining.as_millis())
            .unwrap_or(125)
            .max(1);
        let mut fds = [PollFd::new(tty.as_fd(), PollFlags::POLLIN)];
        if poll(&mut fds, millis)? == 0 {
            break;
        }
        let mut one = [0];
        if tty.read(&mut one)? == 0 {
            break;
        }
        response.push(one[0]);
        if response.ends_with(RESPONSE) {
            return Ok(true);
        }
    }
    Ok(false)
}
