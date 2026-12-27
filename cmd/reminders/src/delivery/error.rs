use crate::{clock, queue};
use snafu::Snafu;
use std::{io, process::ExitStatus};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Queue { source: queue::Error },

    #[snafu(transparent)]
    Clock { source: clock::Error },

    #[snafu(display("the reminder service lock is already held"))]
    Held,

    #[snafu(display("can't start desktop reminder delivery"))]
    Spawn { source: io::Error },

    #[snafu(display(
        "the reminder delivery worker stopped unexpectedly"
    ))]
    Worker,

    #[snafu(display("can't run notify-send"))]
    Run { source: io::Error },

    #[snafu(display("notify-send exited with {status} {stderr}"))]
    Send { status: ExitStatus, stderr: String },

    #[snafu(display("desktop alert pending retry"))]
    Retry {
        #[snafu(source(from(Error, Box::new)))]
        source: Box<Self>,
    },
}
