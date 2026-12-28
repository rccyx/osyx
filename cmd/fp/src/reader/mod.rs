use crate::finger::Finger;
use bus::{DeviceProxy, ManagerProxy};
use error::{
    ClaimSnafu, ConnectSnafu, DeleteSnafu, DeviceSnafu,
    DiscoverSnafu, ListSnafu, ManagerSnafu, PropertySnafu,
    ReleaseSnafu, UnknownFingerSnafu,
};
use snafu::{OptionExt, ResultExt};
use std::{fmt, sync::mpsc::Sender};
use tokio::sync::oneshot;
use zbus::{Connection, OwnedObjectPath};

pub use error::Error;
pub use prompt::Prompt;

mod bus;
mod error;
mod owners;
mod prompt;
mod scan;

pub struct Reader {
    pub path: OwnedObjectPath,
    pub name: String,
    pub scan: Scan,
    pub enrolled: Result<Vec<Finger>, Error>,
}

#[derive(Clone, Copy)]
pub enum Scan {
    Press,
    Swipe,
    Unknown,
}

pub enum Task {
    Enroll(Vec<Finger>),
    Verify(Option<Finger>),
    Remove(Finger),
}

#[derive(Clone, Copy)]
pub enum Activity {
    Enrolling,
    Verifying,
}

#[derive(Clone, Copy)]
pub struct Progress {
    pub activity: Activity,
    pub finger: Option<Finger>,
    pub accepted: u32,
    pub stages: Option<u32>,
    pub prompt: Prompt,
}

pub enum Outcome {
    Enrolled(usize),
    Verified(bool),
    Removed(Finger),
    Cancelled,
}

pub struct Operation {
    pub task: Task,
    pub path: OwnedObjectPath,
    pub scan: Scan,
    pub user: Option<String>,
    pub progress: Sender<Progress>,
    pub cancel: oneshot::Receiver<()>,
}

const NO_PRINTS: &str =
    "net.reactivated.Fprint.Error.NoEnrolledPrints";

pub async fn inventory() -> Result<Vec<Reader>, Error> {
    let connection =
        Connection::system().await.context(ConnectSnafu)?;
    let manager =
        ManagerProxy::new(&connection).await.context(ManagerSnafu)?;
    let paths = manager.get_devices().await.context(DiscoverSnafu)?;
    let mut readers = Vec::with_capacity(paths.len());
    for path in paths {
        readers.push(_reader(&connection, path).await?);
    }
    Ok(readers)
}

pub async fn execute(operation: Operation) -> Result<Outcome, Error> {
    let Operation {
        task,
        path,
        scan,
        user,
        progress,
        mut cancel,
    } = operation;
    let connection =
        Connection::system().await.context(ConnectSnafu)?;
    let device = _proxy(&connection, &path).await?;
    let user = _username(user.as_deref());
    device.claim(user).await.context(ClaimSnafu)?;
    let mut session = scan::Session {
        device: &device,
        cancel: &mut cancel,
        progress: &progress,
        scan,
        user,
    };
    let outcome = _claimed(&mut session, &task).await;
    let release = device.release().await.context(ReleaseSnafu);
    _finish(outcome, release)
}

impl Scan {
    pub const fn prompt(self) -> Prompt {
        match self {
            Self::Press => Prompt::Place,
            Self::Swipe => Prompt::Swipe,
            Self::Unknown => Prompt::Scan,
        }
    }
}

impl fmt::Display for Scan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Press => "Press sensor",
            Self::Swipe => "Swipe sensor",
            Self::Unknown => "Scan type unavailable",
        })
    }
}

impl fmt::Display for Activity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Enrolling => "Enrolling",
            Self::Verifying => "Verifying",
        })
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Enrolled(count) => write!(f, "Enrolled {count}"),
            Self::Verified(true) => {
                f.write_str("Fingerprint matched")
            }
            Self::Verified(false) => {
                f.write_str("Fingerprint didn't match")
            }
            Self::Removed(finger) => write!(f, "Removed {finger}"),
            Self::Cancelled => f.write_str("Cancelled"),
        }
    }
}

// fprintd reads an empty username as whoever is calling
fn _username(user: Option<&str>) -> &str {
    user.unwrap_or_default()
}

async fn _reader(
    connection: &Connection,
    path: OwnedObjectPath,
) -> Result<Reader, Error> {
    let device = _proxy(connection, &path).await?;
    let name = device.name().await.context(PropertySnafu {
        property: "name",
        path: path.clone(),
    })?;
    let scan_type =
        device.scan_type().await.context(PropertySnafu {
            property: "scan type",
            path: path.clone(),
        })?;
    let scan = match scan_type.as_str() {
        "press" => Scan::Press,
        "swipe" => Scan::Swipe,
        _ => Scan::Unknown,
    };
    // listing needs no root, so the TUI side lists as the caller
    let enrolled = _enrolled(&device, "").await;
    Ok(Reader {
        path,
        name,
        scan,
        enrolled,
    })
}

// a failed release mustn't hide the failure that happened while the
// reader was claimed, so both survive when both fail
fn _finish<T>(
    outcome: Result<T, Error>,
    cleanup: Result<(), Error>,
) -> Result<T, Error> {
    match (outcome, cleanup) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
        (Err(error), Err(cleanup)) => Err(Error::Cleanup {
            cleanup: Box::new(cleanup),
            source: Box::new(error),
        }),
    }
}

async fn _claimed(
    session: &mut scan::Session<'_, '_>,
    task: &Task,
) -> Result<Outcome, Error> {
    if session.cancel.try_recv().is_ok() {
        return Ok(Outcome::Cancelled);
    }
    match task {
        Task::Enroll(fingers) => scan::enroll(session, fingers).await,
        Task::Verify(finger) => scan::verify(session, *finger).await,
        Task::Remove(finger) => {
            _remove(session.device, *finger).await
        }
    }
}

async fn _remove(
    device: &DeviceProxy<'_>,
    finger: Finger,
) -> Result<Outcome, Error> {
    device
        .delete_enrolled_finger(&finger.bus_name())
        .await
        .context(DeleteSnafu { finger })?;
    Ok(Outcome::Removed(finger))
}

async fn _proxy(
    connection: &Connection,
    path: &OwnedObjectPath,
) -> Result<DeviceProxy<'static>, Error> {
    DeviceProxy::builder(connection)
        .path(path.clone())
        .build()
        .await
        .context(DeviceSnafu { path: path.clone() })
}

async fn _enrolled(
    device: &DeviceProxy<'_>,
    user: &str,
) -> Result<Vec<Finger>, Error> {
    let names = match device.list_enrolled_fingers(user).await {
        Ok(names) => names,
        Err(zbus::Error::MethodError(name, ..))
            if name.as_str() == NO_PRINTS =>
        {
            return Ok(Vec::new());
        }
        Err(source) => return Err(source).context(ListSnafu),
    };
    names
        .into_iter()
        .map(|name| {
            Finger::from_bus(&name)
                .context(UnknownFingerSnafu { name })
        })
        .collect()
}
