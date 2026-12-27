use pulse::error::PAErr;
use snafu::Snafu;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't create the audio event loop"))]
    Mainloop,

    #[snafu(display("can't create the audio connection"))]
    Context,

    #[snafu(display("can't connect to the audio server"))]
    Connect { source: PAErr },

    #[snafu(display("audio server connection timed out"))]
    ConnectTimeout,

    #[snafu(display("audio event loop failed"))]
    Loop { source: PAErr },

    #[snafu(display("audio event loop stopped"))]
    LoopStopped,

    #[snafu(display("audio server disconnected"))]
    Disconnected { source: PAErr },

    #[snafu(display("audio operation timed out"))]
    OperationTimeout,

    #[snafu(display("audio operation cancelled"))]
    Cancelled,
}
