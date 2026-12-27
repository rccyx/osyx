use crate::MAX_CONFIG;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use ipnet::IpNet;
use snafu::{OptionExt, ResultExt, Snafu, ensure};
use std::{
    fmt,
    net::{IpAddr, SocketAddr},
    str::Utf8Error,
};
use zeroize::Zeroizing;

#[cfg(test)]
#[path = "../../tests/unit/validation.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Preamble,
    Interface,
    Peer,
}

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("configuration is empty"))]
    Empty,

    #[snafu(display("configuration exceeds {limit} bytes"))]
    TooLarge { limit: usize },

    #[snafu(display("configuration contains a NUL byte"))]
    Nul,

    #[snafu(display("configuration isn't UTF-8"))]
    Encoding { source: Utf8Error },

    #[snafu(display("line {line}: control character"))]
    Control { line: usize },

    #[snafu(display("line {line}: expected `key = value`"))]
    Syntax { line: usize },

    #[snafu(display("line {line}: {key} has no value"))]
    Blank { line: usize, key: String },

    #[snafu(display(
        "line {line}: [Interface] must appear once, before any [Peer]"
    ))]
    Interface { line: usize },

    #[snafu(display("line {line}: [Peer] before [Interface]"))]
    Peer { line: usize },

    #[snafu(display(
        "line {line}: {key} isn't allowed in {section}"
    ))]
    Directive {
        line: usize,
        key: String,
        section: Section,
    },

    #[snafu(display("line {line}: invalid {key} value"))]
    Value { line: usize, key: String },

    #[snafu(display(
        "configuration needs an [Interface] and a [Peer]"
    ))]
    Sections,

    #[snafu(display("[Interface] needs exactly one PrivateKey"))]
    PrivateKey,

    #[snafu(display("every [Peer] needs exactly one PublicKey"))]
    PublicKey,
}

#[derive(Clone, Copy)]
enum Count {
    Nothing,
    PrivateKey,
    PublicKey,
}

#[derive(Clone, Copy)]
struct Rule {
    valid: fn(&str) -> bool,
    count: Count,
}

#[derive(Clone, Copy)]
struct Line<'a> {
    number: usize,
    text: &'a str,
}

struct Parser {
    section: Section,
    private_keys: usize,
    peer_keys: usize,
}

const KEY_BYTES: usize = 32;

const MIN_MTU: u16 = 576;

pub fn config(input: &[u8]) -> Result<(), Error> {
    let text = _text(input)?;
    let mut parser = Parser {
        section: Section::Preamble,
        private_keys: 0,
        peer_keys: 0,
    };
    for (index, text) in text.lines().enumerate() {
        parser.line(Line {
            number: index.saturating_add(1),
            text: text.trim(),
        })?;
    }
    parser.finish()
}

impl fmt::Display for Section {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Preamble => "the preamble",
            Self::Interface => "[Interface]",
            Self::Peer => "[Peer]",
        })
    }
}

impl Rule {
    const fn plain(valid: fn(&str) -> bool) -> Self {
        Self {
            valid,
            count: Count::Nothing,
        }
    }
}

impl Parser {
    fn line(&mut self, line: Line<'_>) -> Result<(), Error> {
        if line.text.is_empty() || line.text.starts_with('#') {
            return Ok(());
        }
        ensure!(
            !line.text.chars().any(char::is_control),
            ControlSnafu { line: line.number }
        );
        match line.text {
            "[Interface]" => self._interface(line.number),
            "[Peer]" => self._peer(line.number),
            _ => self._directive(line),
        }
    }

    fn finish(self) -> Result<(), Error> {
        ensure!(self.section == Section::Peer, SectionsSnafu);
        ensure!(self.private_keys == 1, PrivateKeySnafu);
        self._close_peer()
    }

    fn _interface(&mut self, line: usize) -> Result<(), Error> {
        ensure!(
            self.section == Section::Preamble,
            InterfaceSnafu { line }
        );
        self.section = Section::Interface;
        Ok(())
    }

    fn _peer(&mut self, line: usize) -> Result<(), Error> {
        ensure!(
            self.section != Section::Preamble,
            PeerSnafu { line }
        );
        self._close_peer()?;
        self.section = Section::Peer;
        self.peer_keys = 0;
        Ok(())
    }

    fn _close_peer(&self) -> Result<(), Error> {
        if self.section == Section::Peer {
            ensure!(self.peer_keys == 1, PublicKeySnafu);
        }
        Ok(())
    }

    fn _directive(&mut self, line: Line<'_>) -> Result<(), Error> {
        let number = line.number;
        let (key, value) = line
            .text
            .split_once('=')
            .context(SyntaxSnafu { line: number })?;
        let (key, value) = (key.trim(), value.trim());
        ensure!(!value.is_empty(), BlankSnafu { line: number, key });
        let rule =
            _rule(self.section, key).context(DirectiveSnafu {
                line: number,
                key,
                section: self.section,
            })?;
        ensure!(
            (rule.valid)(value),
            ValueSnafu { line: number, key }
        );
        match rule.count {
            Count::Nothing => {}
            Count::PrivateKey => {
                self.private_keys =
                    self.private_keys.saturating_add(1);
            }
            Count::PublicKey => {
                self.peer_keys = self.peer_keys.saturating_add(1);
            }
        }
        Ok(())
    }
}

fn _text(input: &[u8]) -> Result<&str, Error> {
    ensure!(!input.is_empty(), EmptySnafu);
    ensure!(
        input.len() <= MAX_CONFIG,
        TooLargeSnafu { limit: MAX_CONFIG }
    );
    ensure!(!input.contains(&0), NulSnafu);
    std::str::from_utf8(input).context(EncodingSnafu)
}

// hooks like PostUp and SaveConfig run commands as root, so only
// declarative keys are allowed
fn _rule(section: Section, key: &str) -> Option<Rule> {
    match section {
        Section::Preamble => None,
        Section::Interface => _interface_rule(key),
        Section::Peer => _peer_rule(key),
    }
}

fn _interface_rule(key: &str) -> Option<Rule> {
    Some(match key {
        "PrivateKey" => Rule {
            valid: _key,
            count: Count::PrivateKey,
        },
        "Address" => Rule::plain(_networks),
        "DNS" => Rule::plain(_resolvers),
        "MTU" => Rule::plain(_mtu),
        "ListenPort" => Rule::plain(_port),
        "Table" => Rule::plain(_table),
        "FwMark" => Rule::plain(_mark),
        _ => return None,
    })
}

fn _peer_rule(key: &str) -> Option<Rule> {
    Some(match key {
        "PublicKey" => Rule {
            valid: _key,
            count: Count::PublicKey,
        },
        "PresharedKey" => Rule::plain(_key),
        "AllowedIPs" => Rule::plain(_networks),
        "Endpoint" => Rule::plain(_endpoint),
        "PersistentKeepalive" => Rule::plain(_port),
        _ => return None,
    })
}

fn _key(value: &str) -> bool {
    STANDARD.decode(value).is_ok_and(|decoded| {
        Zeroizing::new(decoded).len() == KEY_BYTES
    })
}

fn _networks(value: &str) -> bool {
    value
        .split(',')
        .all(|part| part.trim().parse::<IpNet>().is_ok())
}

fn _resolvers(value: &str) -> bool {
    value.split(',').all(|part| {
        let part = part.trim();
        part.parse::<IpAddr>().is_ok() || _hostname(part)
    })
}

fn _mtu(value: &str) -> bool {
    value.parse::<u16>().is_ok_and(|mtu| mtu >= MIN_MTU)
}

fn _port(value: &str) -> bool {
    value.parse::<u16>().is_ok()
}

fn _table(value: &str) -> bool {
    matches!(value, "auto" | "off")
        || value.parse::<u32>().is_ok_and(|table| table > 0)
}

fn _mark(value: &str) -> bool {
    value == "off"
        || value.parse::<u32>().is_ok()
        || value
            .strip_prefix("0x")
            .is_some_and(|hex| u32::from_str_radix(hex, 16).is_ok())
}

fn _endpoint(value: &str) -> bool {
    if let Ok(socket) = value.parse::<SocketAddr>() {
        return socket.port() > 0;
    }
    value.rsplit_once(':').is_some_and(|(host, port)| {
        _hostname(host)
            && port.parse::<u16>().is_ok_and(|port| port > 0)
    })
}

fn _hostname(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(_label)
}

fn _label(label: &str) -> bool {
    let bytes = label.as_bytes();
    (1..=63).contains(&bytes.len())
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
}
