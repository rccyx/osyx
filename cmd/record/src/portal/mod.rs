mod error;
mod format;
mod pipewire;
mod request;

pub use error::Error;

use crate::{report, source::Sender};
use error::{
    BusSnafu, CloseSnafu, CursorSnafu, NoNodeSnafu, NoStreamsSnafu,
    PortalSnafu, PropertySnafu, ReadTokenSnafu, RemoteSnafu,
    RemoveTokenSnafu, RuntimeSnafu, SessionHandleSnafu,
    SessionPathSnafu, StreamListSnafu, TokenValueSnafu,
    WriteTokenSnafu,
};
use request::{Call, Portal};
use snafu::{IntoError, OptionExt, ResultExt, ensure};
use std::{
    collections::HashMap,
    env, fs, io,
    os::fd::OwnedFd,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};
use zbus::{
    Connection, OwnedObjectPath, OwnedVariant, Proxy, Variant,
};

type Values = HashMap<String, OwnedVariant>;
type Options<'a> = HashMap<&'static str, Variant<'a>>;

struct Session {
    path: OwnedObjectPath,
    connection: Connection,
    fd: OwnedFd,
    node: u32,
}

#[derive(Clone, Copy)]
struct Sources<'a> {
    version: u32,
    token: Option<&'a str>,
}

#[derive(Clone, Copy)]
struct Grant<'a> {
    path: &'a OwnedObjectPath,
    sources: Sources<'a>,
}

const SERVICE: &str = "org.freedesktop.portal.Desktop";
const ROOT: &str = "/org/freedesktop/portal/desktop";
// the portal's bit flags for a monitor source and an embedded cursor
const MONITOR: u32 = 1;
const EMBEDDED: u32 = 2;
// keep the grant until the user revokes it
const PERSIST: u32 = 2;

pub fn run(sender: Sender<'_>) -> Result<(), Error> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context(RuntimeSnafu)?;
    let Some(session) = runtime.block_on(_open(sender.stop))? else {
        return Ok(());
    };
    let Session {
        path,
        connection,
        fd,
        node,
    } = session;
    let streamed =
        pipewire::run(pipewire::Stream { fd, node, sender });
    // the stream's outcome is what matters, and the portal drops the
    // session with our connection anyway
    if let Err(error) = runtime.block_on(_close(&connection, path)) {
        eprintln!("close portal session: {}", report::chain(&error));
    }
    streamed
}

// none means the user cancelled the portal dialog or stopped recording
async fn _open(stop: &AtomicBool) -> Result<Option<Session>, Error> {
    let connection = Connection::session().await.context(BusSnafu)?;
    let proxy = Proxy::new(
        &connection,
        SERVICE,
        ROOT,
        "org.freedesktop.portal.ScreenCast",
    )
    .await
    .context(PortalSnafu)?;
    let version = _version(&proxy).await?;
    let portal = Portal { proxy, stop };
    let Some(path) = _create(&portal).await? else {
        return Ok(None);
    };
    let token_path = _token_path();
    let token =
        token_path.as_deref().map(_token).transpose()?.flatten();
    let grant = Grant {
        path: &path,
        sources: Sources {
            version,
            token: token.as_deref(),
        },
    };
    let Some(mut started) = _start(&portal, grant).await? else {
        return Ok(None);
    };
    let node = _node(&started)?;
    if let Some(file) = &token_path {
        _remember(file, &mut started)?;
    }
    let fd: zbus::OwnedFd = portal
        .proxy
        .call("OpenPipeWireRemote", &(&path, Options::new()))
        .await
        .context(RemoteSnafu)?;
    Ok(Some(Session {
        path,
        connection,
        node,
        fd: fd.into(),
    }))
}

// the stream must carry the cursor, and the version gates tokens
async fn _version(proxy: &Proxy<'_>) -> Result<u32, Error> {
    let cursor_modes: u32 = proxy
        .get_property("AvailableCursorModes")
        .await
        .context(PropertySnafu {
            name: "AvailableCursorModes",
        })?;
    ensure!(cursor_modes & EMBEDDED != 0, CursorSnafu);
    proxy
        .get_property("version")
        .await
        .context(PropertySnafu { name: "version" })
}

async fn _create(
    portal: &Portal<'_>,
) -> Result<Option<OwnedObjectPath>, Error> {
    let options = Options::from([
        ("handle_token", Variant::from("create")),
        ("session_handle_token", Variant::from("record")),
    ]);
    let call = Call {
        method: "CreateSession",
        token: "create",
        body: &options,
    };
    let Some(mut created) = portal.request(&call).await? else {
        return Ok(None);
    };
    let value = created
        .remove("session_handle")
        .context(SessionHandleSnafu)?;
    // older portals send the handle as a string, not an object path
    let path = match &*value {
        Variant::Str(text) => {
            OwnedObjectPath::try_from(text.as_str())
                .context(SessionPathSnafu)?
        }
        Variant::ObjectPath(path) => {
            OwnedObjectPath::from(path.clone())
        }
        _ => return SessionHandleSnafu.fail(),
    };
    Ok(Some(path))
}

async fn _start(
    portal: &Portal<'_>,
    grant: Grant<'_>,
) -> Result<Option<Values>, Error> {
    let Grant { path, sources } = grant;
    let select = Call {
        method: "SelectSources",
        token: "select",
        body: &(path, _sources(sources)),
    };
    if portal.request(&select).await?.is_none() {
        return Ok(None);
    }
    let start = Call {
        method: "Start",
        token: "start",
        body: &(
            path,
            "",
            Options::from([("handle_token", Variant::from("start"))]),
        ),
    };
    portal.request(&start).await
}

async fn _close(
    connection: &Connection,
    path: OwnedObjectPath,
) -> Result<(), Error> {
    let proxy = Proxy::new(
        connection,
        SERVICE,
        path,
        "org.freedesktop.portal.Session",
    )
    .await
    .context(CloseSnafu)?;
    proxy
        .call::<_, _, ()>("Close", &())
        .await
        .context(CloseSnafu)
}

fn _sources(sources: Sources<'_>) -> Options<'_> {
    let Sources { version, token } = sources;
    let mut options = Options::from([
        ("handle_token", Variant::from("select")),
        ("types", Variant::from(MONITOR)),
        ("multiple", Variant::from(false)),
        ("cursor_mode", Variant::from(EMBEDDED)),
    ]);
    // restore tokens arrived in version 4 of the screen cast portal
    if version < 4 {
        return options;
    }
    options.insert("persist_mode", Variant::from(PERSIST));
    if let Some(token) = token {
        options.insert("restore_token", Variant::from(token));
    }
    options
}

fn _node(started: &Values) -> Result<u32, Error> {
    let streams = started.get("streams").context(NoStreamsSnafu)?;
    let Variant::Array(streams) = &**streams else {
        return StreamListSnafu.fail();
    };
    let Some(Variant::Structure(stream)) = streams.first() else {
        return NoStreamsSnafu.fail();
    };
    let Some(Variant::U32(node)) = stream.fields().first() else {
        return NoNodeSnafu.fail();
    };
    Ok(*node)
}

fn _token_path() -> Option<PathBuf> {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(|home| PathBuf::from(home).join(".local/state"))
        })
        .map(|path| path.join("record/portal-token"))
}

fn _token(path: &Path) -> Result<Option<String>, Error> {
    match fs::read_to_string(path) {
        Ok(token) => Ok(Some(token)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(None)
        }
        Err(error) => Err(ReadTokenSnafu { path }.into_error(error)),
    }
}

fn _remember(path: &Path, started: &mut Values) -> Result<(), Error> {
    let Some(token) = started.remove("restore_token") else {
        return _forget(path);
    };
    let token = String::try_from(token).context(TokenValueSnafu)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .context(WriteTokenSnafu { path: parent })?;
    }
    fs::write(path, token).context(WriteTokenSnafu { path })
}

fn _forget(path: &Path) -> Result<(), Error> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(())
        }
        Err(error) => {
            Err(RemoveTokenSnafu { path }.into_error(error))
        }
    }
}
