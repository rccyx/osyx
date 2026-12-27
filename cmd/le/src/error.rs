use crate::{envfile, picker, shell};
use snafu::Snafu;
use std::io;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(transparent)]
    Envfile { source: envfile::Error },

    #[snafu(transparent)]
    Picker { source: picker::Error },

    #[snafu(transparent)]
    Shell { source: shell::Error },

    #[snafu(display(
        "source the le shell integration first \
         (Zsh: source <(command le --shell-init zsh))"
    ))]
    NoIntegration,

    #[snafu(display("can't write the shell integration"))]
    Print { source: io::Error },
}
