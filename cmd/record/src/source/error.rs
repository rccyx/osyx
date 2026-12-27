use crate::{capture, media, portal, region, report};
use snafu::Snafu;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Capture { source: capture::Error },

    #[snafu(display(
        "direct capture failed ({}), then the screen cast portal failed",
        report::chain(direct)
    ))]
    Portal {
        direct: Box<capture::Error>,
        #[snafu(source(from(portal::Error, Box::new)))]
        source: Box<portal::Error>,
    },

    #[snafu(transparent)]
    Frame { source: FrameError },
}

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum FrameError {
    #[snafu(transparent)]
    Pixels { source: media::Error },

    #[snafu(transparent)]
    Region { source: region::Error },
}
