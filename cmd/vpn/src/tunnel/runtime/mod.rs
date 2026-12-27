use super::{Status, Switch, wireguard};
use crate::{
    INTERFACE,
    profile::{Name, Plaintext, input::READ_LIMIT, validate},
};
use clap::Subcommand;
use error::{
    ActiveSnafu, ConfigSnafu, EncodeSnafu, Error, NameSnafu,
    NotRootSnafu, NotTmpfsSnafu, RecordedNameSnafu, ReplySnafu,
    StatfsSnafu, StdinSnafu, SudoUidSnafu, UnfinishedSnafu,
    UnmanagedSnafu,
};
use nix::{
    sys::statfs::{TMPFS_MAGIC, statfs},
    unistd::{geteuid, getuid},
};
use serde::Serialize;
use snafu::{CleanedErrorText, OptionExt, ResultExt, ensure};
use std::{
    env,
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};
use zeroize::Zeroizing;

mod error;
mod permissions;
mod switch;

#[derive(Subcommand)]
pub enum RootAction {
    On { name: String },
    Off,
    Status,
    Inactive { name: String },
}

struct Runtime {
    _base: PathBuf,
    _lock: File,
}

const NAME_FILE: &str = "name";

// runs as root on behalf of the unprivileged vpn process, which reads
// the JSON reply from stdout and the failure chain from stderr
pub fn serve(action: RootAction) -> ExitCode {
    match _execute(action).and_then(|reply| _send(&reply)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let chain: Vec<String> = CleanedErrorText::new(&error)
                .map(|(_, text, _)| text)
                .collect();
            // stderr is the only way back to the parent, so there's
            // nowhere to report a failed write
            let _ = writeln!(io::stderr(), "{}", chain.join(": "));
            ExitCode::FAILURE
        }
    }
}

impl Runtime {
    fn open(uid: u32) -> Result<Self, Error> {
        let run = Path::new("/run");
        ensure!(
            statfs(run).context(StatfsSnafu)?.filesystem_type()
                == TMPFS_MAGIC,
            NotTmpfsSnafu
        );
        let base = run.join(format!("vpn-vault-{uid}"));
        if !permissions::exists(&base)? {
            permissions::create_directory(&base)?;
        }
        permissions::secure_directory(&base)?;
        let lock = permissions::lock(&base.join(".lock"))?;
        Ok(Self {
            _base: base,
            _lock: lock,
        })
    }

    fn current(&self) -> PathBuf {
        self._base.join("current")
    }

    fn previous(&self) -> PathBuf {
        self._base.join("previous")
    }

    fn next(&self) -> PathBuf {
        self._base.join("next")
    }

    fn configuration(&self) -> PathBuf {
        self.current().join(config_file())
    }

    fn current_name(&self) -> Result<Option<Name>, Error> {
        let current = self.current();
        if !permissions::exists(&current)? {
            return Ok(None);
        }
        permissions::secure_directory(&current)?;
        let path = current.join(NAME_FILE);
        let recorded = permissions::read_private(&path)?;
        let name = Name::parse(&recorded)
            .context(RecordedNameSnafu { path })?;
        Ok(Some(name))
    }

    fn ensure_settled(&self) -> Result<(), Error> {
        let leftover = permissions::exists(&self.previous())?
            || permissions::exists(&self.next())?;
        ensure!(!leftover, UnfinishedSnafu { base: &self._base });
        Ok(())
    }

    fn disconnect(&self) -> Result<Option<String>, Error> {
        self.ensure_settled()?;
        let name = self.current_name()?;
        if !wireguard::active()? {
            permissions::discard(&self.current())?;
            return Ok(None);
        }
        let name = name.context(UnmanagedSnafu)?;
        wireguard::down(&self.configuration())?;
        permissions::discard(&self.current())?;
        Ok(Some(name.to_string()))
    }

    fn status(&self) -> Result<Status, Error> {
        self.ensure_settled()?;
        if !wireguard::active()? {
            return Ok(Status::default());
        }
        let name = self.current_name()?.context(UnmanagedSnafu)?;
        Ok(Status {
            profile: Some(name.to_string()),
            peers: wireguard::report()?,
        })
    }

    fn ensure_inactive(&self, name: &Name) -> Result<(), Error> {
        self.ensure_settled()?;
        let connected = wireguard::active()?
            && self.current_name()?.as_ref() == Some(name);
        ensure!(!connected, ActiveSnafu { name: name.clone() });
        Ok(())
    }
}

// wg-quick names the interface after the config file
fn config_file() -> String {
    format!("{INTERFACE}.conf")
}

fn _execute(action: RootAction) -> Result<String, Error> {
    ensure!(geteuid().is_root(), NotRootSnafu);
    let runtime = Runtime::open(_uid()?)?;
    match action {
        RootAction::On { name } => {
            _encode(&_connect(&runtime, &name)?)
        }
        RootAction::Off => _encode(&runtime.disconnect()?),
        RootAction::Status => _encode(&runtime.status()?),
        RootAction::Inactive { name } => {
            let name = Name::parse(&name).context(NameSnafu)?;
            _encode(&runtime.ensure_inactive(&name)?)
        }
    }
}

fn _connect(runtime: &Runtime, name: &str) -> Result<Switch, Error> {
    let name = Name::parse(name).context(NameSnafu)?;
    let mut config = Zeroizing::new(Vec::new());
    io::stdin()
        .take(READ_LIMIT)
        .read_to_end(&mut config)
        .context(StdinSnafu)?;
    // the unprivileged side validated it too, but root trusts nothing
    // it didn't check itself
    validate::config(&config).context(ConfigSnafu)?;
    runtime.connect(Plaintext {
        name: &name,
        config: &config,
    })
}

fn _uid() -> Result<u32, Error> {
    let Some(value) = env::var_os("SUDO_UID") else {
        return Ok(getuid().as_raw());
    };
    let value = value.to_string_lossy();
    value.parse().context(SudoUidSnafu {
        value: value.as_ref(),
    })
}

fn _encode(reply: &impl Serialize) -> Result<String, Error> {
    serde_json::to_string(reply).context(EncodeSnafu)
}

fn _send(reply: &str) -> Result<(), Error> {
    writeln!(io::stdout(), "{reply}").context(ReplySnafu)
}
