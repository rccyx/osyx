mod error;

use error::CopySnafu;
use snafu::ResultExt;
use wl_clipboard_rs::copy::{MimeType, Options, Source};

pub use error::Error;

// marked sensitive so clipboard managers skip keeping a history of it
pub fn copy(code: &str) -> Result<(), Error> {
    let mut options = Options::new();
    options.sensitive(true);
    options
        .copy(Source::Bytes(code.as_bytes().into()), MimeType::Text)
        .context(CopySnafu)
}
