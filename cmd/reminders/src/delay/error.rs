use snafu::Snafu;

#[derive(Debug, Snafu, PartialEq, Eq)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display(
        "enter a delay in hours and minutes, such as 8h45m"
    ))]
    Syntax,

    #[snafu(display("choose a time less than 24 hours from now"))]
    Range,
}
