use super::{
    NAME_FILE, Runtime, config_file,
    error::{Error, MoveSnafu, RemoveSnafu, UnmanagedSnafu},
    permissions,
};
use crate::{
    profile::{Name, Plaintext},
    tunnel::{Switch, wireguard},
};
use snafu::{OptionExt, ResultExt};
use std::fs;

// a switch stages the new profile in next/, parks the active one in
// previous/, then promotes next/ to current/. any leftover directory
// blocks the next operation till it's looked at
impl Runtime {
    pub(super) fn connect(
        &self,
        profile: Plaintext<'_>,
    ) -> Result<Switch, Error> {
        self.ensure_settled()?;
        let active = wireguard::active()?;
        if active && self._connected(profile.name)? {
            return Ok(Switch::Unchanged);
        }
        if !active {
            permissions::discard(&self.current())?;
        }
        self._stage(profile)?;
        if active {
            self._preserve()?;
        }
        self._promote(active)
    }

    fn _connected(&self, name: &Name) -> Result<bool, Error> {
        let current = self.current_name()?.context(UnmanagedSnafu)?;
        Ok(&current == name)
    }

    fn _stage(&self, profile: Plaintext<'_>) -> Result<(), Error> {
        let next = self.next();
        permissions::create_directory(&next)?;
        let staged = permissions::write_private(
            &next.join(NAME_FILE),
            profile.name.as_str().as_bytes(),
        )
        .and_then(|()| {
            permissions::write_private(
                &next.join(config_file()),
                profile.config,
            )
        })
        .and_then(|()| {
            Ok(wireguard::check(&next.join(config_file()))?)
        });
        staged.map_err(|error| self._abandon(error))
    }

    fn _preserve(&self) -> Result<(), Error> {
        if let Err(error) = wireguard::down(&self.configuration()) {
            return Err(self._abandon(Error::Disconnect {
                source: Box::new(error.into()),
            }));
        }
        let Err(source) = fs::rename(self.current(), self.previous())
        else {
            return Ok(());
        };
        let failure = Error::Move {
            from: self.current(),
            to: self.previous(),
            source,
        };
        let failure = match wireguard::up(&self.configuration()) {
            Ok(()) => failure,
            Err(restore) => Error::Rollback {
                base: self._base.clone(),
                failure: Box::new(failure),
                source: Box::new(restore.into()),
            },
        };
        Err(self._abandon(failure))
    }

    fn _promote(&self, preserved: bool) -> Result<Switch, Error> {
        let promoted = fs::rename(self.next(), self.current())
            .context(MoveSnafu {
                from: self.next(),
                to: self.current(),
            })
            .and_then(|()| Ok(wireguard::up(&self.configuration())?));
        if let Err(failure) = promoted {
            return Err(self._rollback(failure));
        }
        if preserved {
            let previous = self.previous();
            fs::remove_dir_all(&previous)
                .context(RemoveSnafu { path: previous })?;
        }
        Ok(Switch::Connected)
    }

    fn _rollback(&self, failure: Error) -> Error {
        match self._restore() {
            Ok(()) => Error::Restored {
                source: Box::new(failure),
            },
            Err(error) => Error::Rollback {
                base: self._base.clone(),
                failure: Box::new(failure),
                source: Box::new(error),
            },
        }
    }

    fn _restore(&self) -> Result<(), Error> {
        if wireguard::active()? {
            wireguard::down(&self.configuration())?;
        }
        permissions::discard(&self.current())?;
        if permissions::exists(&self.previous())? {
            fs::rename(self.previous(), self.current()).context(
                MoveSnafu {
                    from: self.previous(),
                    to: self.current(),
                },
            )?;
            wireguard::up(&self.configuration())?;
        }
        permissions::discard(&self.next())
    }

    // keeps the original failure primary when cleaning up next/ fails too
    fn _abandon(&self, error: Error) -> Error {
        let next = self.next();
        match fs::remove_dir_all(&next) {
            Ok(()) => error,
            Err(cleanup) => Error::Abandoned {
                path: next,
                cleanup,
                source: Box::new(error),
            },
        }
    }
}
