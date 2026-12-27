use error::{
    BlankSnafu, DatabaseSnafu, DirectorySnafu, FileSnafu, LockSnafu,
    MultilineSnafu, PermissionsSnafu, QuerySnafu, RecordSnafu,
    SaveSnafu, SetupSnafu, StaleSnafu, StateSnafu, TransactionSnafu,
    UpdateSnafu,
};
use nix::{
    errno::Errno,
    fcntl::{Flock, FlockArg},
};
use rusqlite::{Connection, Params, Row, params};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    env,
    fs::{self, File, OpenOptions},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    time::Duration,
};

pub use error::Error;

mod error;
#[cfg(test)]
#[path = "../../tests/unit/queue.rs"]
mod tests;

pub struct Queue {
    _db: Connection,
    _directory: PathBuf,
}

#[derive(Clone)]
pub struct Reminder {
    pub id: i64,
    pub message: String,
    pub due: i64,
    pub done: Option<i64>,
    pub sent: Option<i64>,
    pub retry_at: i64,
    _revision: i64,
}

pub struct Draft {
    pub message: String,
    pub due: i64,
}

pub enum Change {
    Edit(Draft),
    Snooze(i64),
    Done(i64),
}

pub struct Mutation<'a> {
    pub reminder: &'a Reminder,
    pub change: Change,
}

#[derive(Clone, Copy)]
pub enum Delivery {
    Sent(i64),
    Retry(i64),
}

#[derive(Clone, Copy)]
pub struct Receipt<'a> {
    pub batch: &'a [Reminder],
    pub outcome: Delivery,
}

struct Select<'a, P> {
    sql: &'a str,
    arguments: P,
}

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS reminders (
        id INTEGER PRIMARY KEY,
        message TEXT NOT NULL,
        due INTEGER NOT NULL,
        done INTEGER,
        sent INTEGER,
        retry_at INTEGER NOT NULL DEFAULT 0,
        revision INTEGER NOT NULL DEFAULT 0
    ) STRICT;
    CREATE INDEX IF NOT EXISTS pending_delivery ON reminders(due, retry_at)
        WHERE done IS NULL AND sent IS NULL;
";
const COLUMNS: &str =
    "id, message, due, done, sent, retry_at, revision";
const EDIT: &str = "UPDATE reminders SET message = ?1, due = ?2,
     sent = CASE WHEN due = ?2 THEN sent END,
     retry_at = CASE WHEN due = ?2 THEN retry_at ELSE 0 END,
     revision = revision + 1
     WHERE id = ?3 AND revision = ?4 AND done IS NULL";
const SNOOZE: &str = "UPDATE reminders SET due = ?1, sent = NULL,
     retry_at = 0, revision = revision + 1
     WHERE id = ?2 AND revision = ?3 AND done IS NULL";
const DONE: &str = "UPDATE reminders SET done = ?1, retry_at = 0,
     revision = revision + 1
     WHERE id = ?2 AND revision = ?3 AND done IS NULL";
const DELIVERED: &str = "UPDATE reminders SET sent = ?1, retry_at = ?2
     WHERE id = ?3 AND revision = ?4 AND done IS NULL AND sent IS NULL";
const LOCK_WAIT: Duration = Duration::from_secs(3);

impl Queue {
    pub fn open() -> Result<Self, Error> {
        let state = _state().context(StateSnafu)?;
        Self::_open(&state.join("reminders"))
    }

    // another holder means a service already delivers, which is a
    // normal answer rather than a failure
    pub fn service_lock(&self) -> Result<Option<Flock<File>>, Error> {
        let path = self._directory.join("service.lock");
        let file = _private_file(&path)?;
        match Flock::lock(file, FlockArg::LockExclusiveNonblock) {
            Ok(lock) => Ok(Some(lock)),
            Err((_, Errno::EAGAIN)) => Ok(None),
            Err((_, error)) => Err(error).context(LockSnafu),
        }
    }

    pub fn add(&self, draft: &Draft) -> Result<i64, Error> {
        let message = _message(&draft.message)?;
        self._db
            .execute(
                "INSERT INTO reminders (message, due) VALUES (?1, ?2)",
                params![message, draft.due],
            )
            .context(SaveSnafu)?;
        Ok(self._db.last_insert_rowid())
    }

    pub fn list(
        &self,
        history: bool,
    ) -> Result<Vec<Reminder>, Error> {
        let order = if history {
            "WHERE done IS NOT NULL ORDER BY done DESC, id DESC"
        } else {
            "WHERE done IS NULL ORDER BY due, id"
        };
        self._select(Select {
            sql: &format!("SELECT {COLUMNS} FROM reminders {order}"),
            arguments: [],
        })
    }

    // the revision check turns a concurrent change into a stale error
    // instead of a lost update
    pub fn change(
        &self,
        mutation: Mutation<'_>,
    ) -> Result<(), Error> {
        let Mutation { reminder, change } = mutation;
        let id = reminder.id;
        let revision = reminder._revision;
        let changed = match change {
            Change::Edit(draft) => {
                let message = _message(&draft.message)?;
                self._db.execute(
                    EDIT,
                    params![message, draft.due, id, revision],
                )
            }
            Change::Snooze(due) => {
                self._db.execute(SNOOZE, params![due, id, revision])
            }
            Change::Done(now) => {
                self._db.execute(DONE, params![now, id, revision])
            }
        }
        .context(UpdateSnafu { id })?;
        ensure!(changed == 1, StaleSnafu { id });
        Ok(())
    }

    pub fn due(&self, now: i64) -> Result<Vec<Reminder>, Error> {
        self._select(Select {
            sql: &format!(
                "SELECT {COLUMNS} FROM reminders
                 WHERE done IS NULL AND sent IS NULL AND due <= ?1
                 AND retry_at <= ?1 ORDER BY due, id"
            ),
            arguments: [now],
        })
    }

    pub fn record_delivery(
        &mut self,
        receipt: Receipt<'_>,
    ) -> Result<(), Error> {
        let Receipt { batch, outcome } = receipt;
        let transaction =
            self._db.transaction().context(TransactionSnafu)?;
        let mut update = transaction
            .prepare(DELIVERED)
            .context(TransactionSnafu)?;
        for reminder in batch {
            let id = reminder.id;
            let arguments = params![
                outcome.sent(),
                outcome.retry_at(),
                id,
                reminder._revision
            ];
            update.execute(arguments).context(RecordSnafu { id })?;
        }
        drop(update);
        transaction.commit().context(TransactionSnafu)
    }

    fn _open(directory: &Path) -> Result<Self, Error> {
        fs::create_dir_all(directory)
            .context(DirectorySnafu { path: directory })?;
        fs::set_permissions(
            directory,
            fs::Permissions::from_mode(0o700),
        )
        .context(PermissionsSnafu { path: directory })?;
        let path = directory.join("reminders.sqlite3");
        _private_file(&path)?;
        let db = Connection::open(&path)
            .context(DatabaseSnafu { path: &path })?;
        db.busy_timeout(LOCK_WAIT).context(SetupSnafu {
            step: "set the reminder database lock timeout",
        })?;
        db.execute_batch("PRAGMA synchronous = FULL;").context(
            SetupSnafu {
                step: "enable durable reminder commits",
            },
        )?;
        db.execute_batch(SCHEMA).context(SetupSnafu {
            step: "initialize the reminder database",
        })?;
        Ok(Self {
            _db: db,
            _directory: directory.to_owned(),
        })
    }

    fn _select(
        &self,
        select: Select<'_, impl Params>,
    ) -> Result<Vec<Reminder>, Error> {
        self._db
            .prepare(select.sql)
            .context(QuerySnafu)?
            .query_map(select.arguments, _reminder)
            .context(QuerySnafu)?
            .collect::<rusqlite::Result<_>>()
            .context(QuerySnafu)
    }
}

impl Delivery {
    const fn sent(self) -> Option<i64> {
        match self {
            Self::Sent(now) => Some(now),
            Self::Retry(_) => None,
        }
    }

    const fn retry_at(self) -> i64 {
        match self {
            Self::Sent(_) => 0,
            Self::Retry(when) => when,
        }
    }
}

fn _reminder(row: &Row<'_>) -> rusqlite::Result<Reminder> {
    Ok(Reminder {
        id: row.get(0)?,
        message: row.get(1)?,
        due: row.get(2)?,
        done: row.get(3)?,
        sent: row.get(4)?,
        retry_at: row.get(5)?,
        _revision: row.get(6)?,
    })
}

// a relative XDG_STATE_HOME is invalid by spec, so it's ignored
fn _state() -> Option<PathBuf> {
    let xdg = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    let home = || {
        env::var_os("HOME")
            .map(|home| PathBuf::from(home).join(".local/state"))
    };
    xdg.or_else(home)
}

fn _message(text: &str) -> Result<&str, Error> {
    let message = text.trim();
    ensure!(!message.is_empty(), BlankSnafu);
    ensure!(!message.chars().any(char::is_control), MultilineSnafu);
    Ok(message)
}

fn _private_file(path: &Path) -> Result<File, Error> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)
        .context(FileSnafu { path })
}
