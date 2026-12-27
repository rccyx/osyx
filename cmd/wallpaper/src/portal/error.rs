use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't start the async runtime"))]
    Runtime { source: io::Error },

    #[snafu(display("can't answer on the session bus"))]
    Bus { source: zbus::Error },
}
