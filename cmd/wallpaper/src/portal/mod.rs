mod error;
#[cfg(test)]
#[path = "../../tests/unit/portal.rs"]
mod tests;

use crate::swww;
use error::{BusSnafu, RuntimeSnafu};
use snafu::ResultExt;
use std::{
    collections::HashMap, path::PathBuf, sync::Arc, time::Duration,
};
use tokio::{runtime::Builder, sync::Notify, time::timeout};
use url::Url;
use zbus::{ObjectPath, Variant};

pub use error::Error;

const NAME: &str = "org.freedesktop.impl.portal.desktop.osyx";
const PATH: &str = "/org/freedesktop/portal/desktop";

// D-Bus starts it again for the next picture
const IDLE: Duration = Duration::from_secs(10);

const DONE: u32 = 0;
const FAILED: u32 = 2;

struct Backend {
    _asked: Arc<Notify>,
}

#[expect(
    clippy::too_many_arguments,
    clippy::needless_pass_by_value,
    reason = "the wallpaper portal fixes the arguments"
)]
#[zbus::interface(name = "org.freedesktop.impl.portal.Wallpaper")]
impl Backend {
    #[zbus(name = "SetWallpaperURI")]
    fn set_wallpaper_uri(
        &self,
        _handle: ObjectPath<'_>,
        _app_id: &str,
        _parent_window: &str,
        uri: &str,
        options: HashMap<String, Variant<'_>>,
    ) -> u32 {
        self._asked.notify_one();
        let Some(file) = _picture(uri, &options) else {
            eprintln!("wallpaper: can't use {uri:?} as a wallpaper");
            return FAILED;
        };
        match swww::apply(&file) {
            Ok(()) => DONE,
            Err(error) => {
                eprintln!(
                    "wallpaper: {}",
                    tui::escape_control(&tui::error_chain(&error))
                );
                FAILED
            }
        }
    }
}

pub fn serve() -> Result<(), Error> {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .context(RuntimeSnafu)?
        .block_on(_answer())
        .context(BusSnafu)
}

async fn _answer() -> zbus::Result<()> {
    let asked = Arc::new(Notify::new());
    let backend = Backend {
        _asked: Arc::clone(&asked),
    };
    let _connection = zbus::connection::Builder::session()
        .serve_at(PATH, backend)
        .name(NAME)
        .build()
        .await?;
    while timeout(IDLE, asked.notified()).await.is_ok() {}
    Ok(())
}

// swww only does the desktop, not the lock screen
fn _picture(
    uri: &str,
    options: &HashMap<String, Variant<'_>>,
) -> Option<PathBuf> {
    if let Some(Variant::Str(place)) = options.get("set-on")
        && place.as_str() == "lockscreen"
    {
        return None;
    }
    Url::parse(uri).ok()?.to_file_path().ok()
}
