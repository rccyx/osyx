use super::{
    Error, Gpg, Invocation,
    error::{
        EncryptionSnafu, LocalSnafu, ReadSnafu, ScratchSnafu,
        SigningSnafu, UnavailableSnafu,
    },
};
use snafu::{OptionExt, ResultExt, ensure};
use std::io::{Read, Seek};

#[derive(Clone)]
pub struct Key {
    pub fingerprint: String,
    pub identity: String,
    _encryption: Access,
    _signing: Access,
}

#[derive(Clone, Copy)]
pub struct Recipient<'a> {
    pub fingerprint: &'a str,
    pub local: bool,
}

#[derive(Clone, Copy)]
enum Access {
    Unavailable,
    Public,
    Private,
}

// one colon-listing line, see doc/DETAILS in the GnuPG sources
struct Record<'a> {
    _kind: &'a str,
    _usable: bool,
    _secret: bool,
    _capabilities: &'a str,
    _value: &'a str,
}

struct Listing {
    _keys: Vec<Key>,
    _primary: bool,
}

pub fn list(gpg: &Gpg<'_>) -> Result<Vec<Key>, Error> {
    let mut output = tempfile::tempfile().context(ScratchSnafu)?;
    let Invocation {
        _command: mut command,
        _records: records,
    } = gpg._command()?;
    command.args([
        "--with-colons",
        "--with-fingerprint",
        "--with-secret",
        "--list-keys",
    ]);
    command.stdout(output.try_clone().context(ScratchSnafu)?);
    gpg._run(Invocation {
        _command: command,
        _records: records,
    })?
    .check()?;
    output.rewind().context(ReadSnafu)?;
    let mut text = String::new();
    output.read_to_string(&mut text).context(ReadSnafu)?;
    Ok(_parse(&text))
}

pub fn recipient(
    keys: &[Key],
    recipient: Recipient<'_>,
) -> Result<Key, Error> {
    let Recipient { fingerprint, local } = recipient;
    let key = _find(keys, fingerprint)?;
    ensure!(
        key.encryption(),
        EncryptionSnafu {
            fingerprint: &key.fingerprint
        }
    );
    ensure!(
        !local || key.decrypt(),
        LocalSnafu {
            fingerprint: &key.fingerprint
        }
    );
    Ok(key)
}

pub fn signer(keys: &[Key], fingerprint: &str) -> Result<Key, Error> {
    let key = _find(keys, fingerprint)?;
    ensure!(
        key.sign_local(),
        SigningSnafu {
            fingerprint: &key.fingerprint
        }
    );
    Ok(key)
}

impl Key {
    pub const fn encryption(&self) -> bool {
        !matches!(self._encryption, Access::Unavailable)
    }

    pub const fn decrypt(&self) -> bool {
        matches!(self._encryption, Access::Private)
    }

    pub const fn signing(&self) -> bool {
        !matches!(self._signing, Access::Unavailable)
    }

    pub const fn sign_local(&self) -> bool {
        matches!(self._signing, Access::Private)
    }

    pub fn description(&self) -> String {
        let encrypt = if self.encryption() { "encrypt " } else { "" };
        let sign = if self.signing() { "sign " } else { "" };
        let local = if self.decrypt() || self.sign_local() {
            "private key"
        } else {
            "public only"
        };
        format!("{}  {encrypt}{sign}{local}", self.label())
    }

    pub fn label(&self) -> String {
        format!("{}  {}", self.identity, self.fingerprint)
    }
}

impl Access {
    const fn _new(public: bool, private: bool) -> Self {
        match (public, private) {
            (true, true) => Self::Private,
            (true, false) => Self::Public,
            (false, _) => Self::Unavailable,
        }
    }

    const fn _include(&mut self, private: bool) {
        if private && matches!(self, Self::Public) {
            *self = Self::Private;
        }
    }
}

impl Listing {
    fn _feed(&mut self, record: &Record<'_>) {
        match record._kind {
            "pub" => self._public(record),
            "fpr" => self._fingerprint(record),
            "sub" => self._subkey(record),
            "uid" => self._user(record),
            _ => {}
        }
    }

    fn _public(&mut self, record: &Record<'_>) {
        let caps = record._capabilities;
        self._keys.push(Key {
            fingerprint: String::new(),
            identity: String::new(),
            _encryption: Access::_new(
                record._usable && caps.contains('E'),
                record._secret && caps.contains('e'),
            ),
            _signing: Access::_new(
                record._usable && caps.contains('S'),
                record._secret && caps.contains('s'),
            ),
        });
        self._primary = true;
    }

    // only the fingerprint right after pub belongs to the primary key,
    // later ones are subkeys
    fn _fingerprint(&mut self, record: &Record<'_>) {
        if !self._primary {
            return;
        }
        self._primary = false;
        if let Some(key) = self._keys.last_mut() {
            record._value.clone_into(&mut key.fingerprint);
        }
    }

    fn _subkey(&mut self, record: &Record<'_>) {
        self._primary = false;
        let usable = record._usable && record._secret;
        let caps = record._capabilities;
        if let Some(key) = self._keys.last_mut() {
            key._encryption._include(usable && caps.contains('e'));
            key._signing._include(usable && caps.contains('s'));
        }
    }

    // the first user id is the primary one
    fn _user(&mut self, record: &Record<'_>) {
        if let Some(key) = self
            ._keys
            .last_mut()
            .filter(|key| key.identity.is_empty())
        {
            key.identity = gpg_store::decode_user_id(record._value);
        }
    }
}

fn _find(keys: &[Key], fingerprint: &str) -> Result<Key, Error> {
    let fingerprint = gpg_store::fingerprint(fingerprint)?;
    keys.iter()
        .find(|key| key.fingerprint == fingerprint)
        .cloned()
        .context(UnavailableSnafu { fingerprint })
}

fn _parse(text: &str) -> Vec<Key> {
    let mut listing = Listing {
        _keys: Vec::new(),
        _primary: false,
    };
    for line in text.lines() {
        listing._feed(&_record(line));
    }
    listing._keys.retain(|key| !key.fingerprint.is_empty());
    listing._keys
}

// missing trailing fields read as empty, gpg omits them freely
fn _record(line: &str) -> Record<'_> {
    let fields: Vec<_> = line.split(':').collect();
    let field =
        |index: usize| fields.get(index).copied().unwrap_or("");
    let capabilities = field(11);
    Record {
        _kind: field(0),
        _usable: !matches!(field(1), "r" | "e" | "d" | "i")
            && !capabilities.contains('D'),
        _secret: !matches!(field(14), "" | "#"),
        _capabilities: capabilities,
        _value: field(9),
    }
}
