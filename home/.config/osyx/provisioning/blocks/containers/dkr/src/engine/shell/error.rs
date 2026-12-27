use super::super::Kind;
use bollard::errors::Error as Docker;
use nix::errno::Errno;
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display(
        "a {} has no shell, select a container or image",
        kind.noun()
    ))]
    Unsupported { kind: Kind },

    #[snafu(display("can't look for {path} in container {id}"))]
    Lookup {
        id: String,
        path: String,
        source: Docker,
    },

    #[snafu(display(
        "{target} has no bash, sh or ash in /bin or /usr/bin"
    ))]
    Missing { target: String },

    #[snafu(display("can't create a shell in container {id}"))]
    CreateExec { id: String, source: Docker },

    #[snafu(display("can't start the shell in container {id}"))]
    StartExec { id: String, source: Docker },

    #[snafu(display(
        "Docker didn't attach the shell in container {id}"
    ))]
    Detached { id: String },

    #[snafu(display(
        "can't read the shell's exit in container {id}"
    ))]
    InspectExec { id: String, source: Docker },

    #[snafu(display("can't create a container from image {image}"))]
    Temporary { image: String, source: Docker },

    #[snafu(display("can't attach to container {id}"))]
    Attach { id: String, source: Docker },

    #[snafu(display("can't start container {id}"))]
    Start { id: String, source: Docker },

    #[snafu(display("can't read the exit status of container {id}"))]
    InspectContainer { id: String, source: Docker },

    #[snafu(display(
        "can't remove temporary container {id}{}",
        _after(session.as_deref())
    ))]
    Cleanup {
        id: String,
        session: Option<Box<Self>>,
        source: Docker,
    },

    #[snafu(display("can't open /dev/tty"))]
    Tty { source: io::Error },

    #[snafu(display("can't switch the terminal to raw mode"))]
    RawMode { source: io::Error },

    #[snafu(display("can't set up the terminal input reader"))]
    Reader { source: io::Error },

    #[snafu(display("the terminal input reader panicked"))]
    ReaderPanicked,

    #[snafu(display("can't wait for terminal input"))]
    Poll { source: Errno },

    #[snafu(display("can't read terminal input"))]
    Read { source: io::Error },

    #[snafu(display("terminal input closed"))]
    InputClosed,

    #[snafu(display("can't send input to the shell"))]
    Input { source: io::Error },

    #[snafu(display("the shell's output stream failed"))]
    Output { source: Docker },

    #[snafu(display("can't write shell output to the terminal"))]
    Show { source: io::Error },

    #[snafu(display("can't watch for terminal resizes"))]
    Signal { source: io::Error },

    #[snafu(display("the terminal resize signal closed"))]
    SignalClosed,

    #[snafu(display("can't read the terminal size"))]
    Size { source: io::Error },

    #[snafu(display("can't resize the shell"))]
    Resize { source: Docker },
}

// the session's own failure rides along so neither error gets lost
fn _after(session: Option<&Error>) -> String {
    session.map_or_else(String::new, |error| {
        format!(
            " after the shell failed: {}",
            tui::error_chain(error)
        )
    })
}
