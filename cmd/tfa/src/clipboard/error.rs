use snafu::Snafu;
use wl_clipboard_rs::copy::Error as CopyError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't copy the code to the Wayland clipboard"))]
    Copy { source: CopyError },
}
