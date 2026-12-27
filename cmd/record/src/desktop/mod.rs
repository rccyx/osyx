mod error;

pub use error::Error;

use error::{BusSnafu, ClipboardSnafu, NotifySnafu, RuntimeSnafu};
use snafu::ResultExt;
use std::{collections::HashMap, path::Path};
use wl_clipboard_rs::copy::{MimeType, Options, Source};
use zbus::{Connection, Proxy, Variant};

const NOTIFICATIONS: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

pub fn notify(summary: &str, body: &str) -> Result<(), Error> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context(RuntimeSnafu)?;
    runtime.block_on(_send(summary, body))
}

pub fn clipboard(path: &Path) -> Result<(), Error> {
    let mut options = Options::new();
    options.foreground(true);
    options
        .prepare_copy(
            Source::Bytes(path.as_os_str().as_encoded_bytes().into()),
            MimeType::Text,
        )
        .context(ClipboardSnafu)?
        .serve()
        .context(ClipboardSnafu)
}

async fn _send(summary: &str, body: &str) -> Result<(), Error> {
    let connection = Connection::session().await.context(BusSnafu)?;
    let proxy =
        Proxy::new(&connection, NOTIFICATIONS, PATH, NOTIFICATIONS)
            .await
            .context(NotifySnafu)?;
    // the id only matters for replacing a notification, and record
    // never does
    let _id: u32 = proxy
        .call(
            "Notify",
            &(
                "record",
                0_u32,
                "",
                summary,
                body,
                Vec::<String>::new(),
                HashMap::<String, Variant<'_>>::new(),
                -1_i32,
            ),
        )
        .await
        .context(NotifySnafu)?;
    Ok(())
}
