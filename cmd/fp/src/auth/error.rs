use snafu::Snafu;
use std::{io, path::PathBuf};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("PAM include loop at {service}"))]
    Loop { service: String },

    #[snafu(display("invalid PAM service name {service:?}"))]
    Service { service: String },

    #[snafu(display(
        "neither XDG_CONFIG_HOME nor HOME is an absolute path"
    ))]
    Home,

    #[snafu(display("can't read {}", path.display()))]
    Read { path: PathBuf, source: io::Error },
}
