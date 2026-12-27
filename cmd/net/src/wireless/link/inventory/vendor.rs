use super::error::{EntrySnafu, Error, RegistrySnafu};
use crate::model::Maker;
use snafu::{OptionExt, ResultExt};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

pub(super) struct Registry {
    _prefixes: HashMap<Prefix, String>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct Prefix {
    pub bits: u8,
    pub value: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Format {
    // IEEE's own CSV export, shipped by Debian's ieee-data
    Csv,
    // IEEE's text export, shipped by hwdata
    Text,
    // nmap-mac-prefixes, one hex prefix and a name per line
    Nmap,
}

#[derive(Clone, Copy)]
struct Row<'a> {
    path: &'a Path,
    number: usize,
    text: &'a str,
    format: Format,
}

struct Entry {
    prefix: Prefix,
    name: String,
}

// each group is one package's copy of the IEEE registry, the first
// installed group wins so two copies don't get merged
const GROUPS: [&[&str]; 3] = [
    &[
        "/usr/share/ieee-data/oui.csv",
        "/usr/share/ieee-data/mam.csv",
        "/usr/share/ieee-data/oui36.csv",
        "/usr/share/ieee-data/iab.csv",
    ],
    &["/usr/share/hwdata/oui.txt"],
    &["/usr/share/nmap/nmap-mac-prefixes"],
];
// MA-S and IAB blocks sit inside MA-L blocks, so the longest match wins
const WIDTHS: [u8; 3] = [36, 28, 24];
const ADDRESS_BITS: u8 = 48;
// the locally administered bit, set on randomized addresses
const LOCAL: u64 = 0x0200_0000_0000;

impl Registry {
    pub fn maker(&self, mac: &str) -> Maker {
        let Some(address) = address(mac) else {
            return Maker::Unlisted;
        };
        WIDTHS
            .iter()
            .find_map(|bits| {
                self._prefixes.get(&_prefix(address, *bits))
            })
            .map_or(Maker::Unlisted, |name| {
                Maker::Named(name.clone())
            })
    }
}

// a missing list is an answer, maker names just stay unknown
pub(super) fn load(
    choice: Option<&Path>,
) -> Result<Option<Registry>, Error> {
    let paths: Vec<PathBuf> =
        choice.map_or_else(_installed, |path| vec![path.to_owned()]);
    if paths.is_empty() {
        return Ok(None);
    }
    let mut prefixes = HashMap::new();
    for path in &paths {
        let text = fs::read_to_string(path)
            .context(RegistrySnafu { path })?;
        prefixes.extend(
            _entries(path, &text)?
                .into_iter()
                .map(|entry| (entry.prefix, entry.name)),
        );
    }
    Ok(Some(Registry {
        _prefixes: prefixes,
    }))
}

pub(super) fn private(mac: &str) -> bool {
    address(mac).is_some_and(|address| address & LOCAL != 0)
}

pub(super) fn address(mac: &str) -> Option<u64> {
    let octets: Vec<&str> = mac.split(':').collect();
    if octets.len() != 6 {
        return None;
    }
    octets.iter().try_fold(0_u64, |address, octet| {
        let value = u8::from_str_radix(octet, 16).ok()?;
        Some(address.checked_shl(8)? | u64::from(value))
    })
}

pub(super) fn prefix(hex: &str) -> Option<Prefix> {
    if ![6, 7, 9].contains(&hex.len()) {
        return None;
    }
    let value = u64::from_str_radix(hex, 16).ok()?;
    let bits = u8::try_from(hex.len().checked_mul(4)?).ok()?;
    Some(Prefix { bits, value })
}

fn _installed() -> Vec<PathBuf> {
    GROUPS
        .iter()
        .map(|group| {
            group
                .iter()
                .map(PathBuf::from)
                .filter(|path| path.is_file())
                .collect::<Vec<_>>()
        })
        .find(|present| !present.is_empty())
        .unwrap_or_default()
}

fn _entries(path: &Path, text: &str) -> Result<Vec<Entry>, Error> {
    let format = _format(text);
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let row = Row {
            path,
            number: index.saturating_add(1),
            text: line.trim_end_matches('\r'),
            format,
        };
        entries.extend(_entry(row)?);
    }
    Ok(entries)
}

fn _format(text: &str) -> Format {
    if text.starts_with("Registry,Assignment") {
        return Format::Csv;
    }
    if text.contains("(hex)") {
        return Format::Text;
    }
    Format::Nmap
}

// lines that carry no assignment, like headers, comments and address
// continuations, are skipped, anything else has to parse
fn _entry(row: Row<'_>) -> Result<Option<Entry>, Error> {
    let parsed = match row.format {
        Format::Csv if row.number == 1 => return Ok(None),
        Format::Csv => _csv(row.text),
        Format::Text if !row.text.contains("(hex)") => {
            return Ok(None);
        }
        Format::Text => _text(row.text),
        Format::Nmap if _blank(row.text) => return Ok(None),
        Format::Nmap => _nmap(row.text),
    };
    let entry = parsed.context(EntrySnafu {
        path: row.path,
        line: row.number,
    })?;
    Ok(Some(entry))
}

fn _csv(line: &str) -> Option<Entry> {
    let (_registry, rest) = line.split_once(',')?;
    let (assignment, rest) = rest.split_once(',')?;
    Some(Entry {
        prefix: prefix(assignment)?,
        name: _field(rest)?,
    })
}

fn _text(line: &str) -> Option<Entry> {
    let (hex, name) = line.split_once("(hex)")?;
    let hex = hex.trim().replace('-', "");
    Some(Entry {
        prefix: prefix(&hex).filter(|found| found.bits == 24)?,
        name: name.trim().to_owned(),
    })
}

fn _nmap(line: &str) -> Option<Entry> {
    let (hex, name) = line.split_once(char::is_whitespace)?;
    Some(Entry {
        prefix: prefix(hex)?,
        name: name.trim().to_owned(),
    })
}

fn _blank(line: &str) -> bool {
    let line = line.trim();
    line.is_empty() || line.starts_with('#')
}

// a quoted CSV field doubles its quotes and may hold commas
fn _field(rest: &str) -> Option<String> {
    let Some(quoted) = rest.strip_prefix('"') else {
        return rest
            .split(',')
            .next()
            .map(|name| name.trim().to_owned());
    };
    let mut name = String::new();
    let mut chars = quoted.chars().peekable();
    while let Some(next) = chars.next() {
        if next != '"' {
            name.push(next);
            continue;
        }
        if chars.next_if_eq(&'"').is_none() {
            return Some(name);
        }
        name.push('"');
    }
    // the closing quote never came
    None
}

fn _prefix(address: u64, bits: u8) -> Prefix {
    let shift = u32::from(ADDRESS_BITS.saturating_sub(bits));
    Prefix {
        bits,
        value: address.checked_shr(shift).unwrap_or(0),
    }
}

#[cfg(test)]
#[path = "../../../../tests/unit/vendor.rs"]
mod tests;
