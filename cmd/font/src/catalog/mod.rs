mod error;

use crate::system;
use error::{NoFacesSnafu, ScanSnafu};
use snafu::{ResultExt, ensure};
use std::{
    ffi::OsStr,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
};

pub use error::Error;

#[derive(Clone, PartialEq, Eq)]
pub struct Face {
    pub family: String,
    pub style: String,
    pub file: PathBuf,
    pub index: u32,
    _weight: u16,
    _width: u16,
    _slant: u16,
}

const FIELDS: &str = "%{family[0]}\x1f%{style[0]}\x1f%{index}\x1f%{weight}\x1f\
    %{width}\x1f%{slant}\x1f%{variable}\x1f%{scalable}\x1f%{file}\x1e";

pub fn list() -> Result<Vec<Face>, Error> {
    let mut faces =
        _read(Command::new("fc-list").args(["-f", FIELDS]))?;
    faces.sort_by_cached_key(|face| {
        (
            face.family.to_lowercase(),
            face._weight,
            face._width,
            face._slant,
            face.style.clone(),
            face.file.clone(),
            face.index,
        )
    });
    faces.dedup();
    Ok(faces)
}

pub fn scan(path: &Path) -> Result<Vec<Face>, Error> {
    let faces =
        _read(Command::new("fc-scan").args(["-f", FIELDS]).arg(path))
            .context(ScanSnafu { path })?;
    ensure!(!faces.is_empty(), NoFacesSnafu { path });
    Ok(faces)
}

impl Face {
    pub fn label(&self) -> String {
        format!("{} · {}", self.family, self.style)
    }

    pub fn description(&self, points: u16) -> String {
        let (weight, width, slant) = (
            self._weight_name(),
            self._width_name(),
            self._slant_name(),
        );
        let variant =
            if self.style.to_lowercase().contains("small caps") {
                "Small-Caps"
            } else {
                ""
            };
        let style = format!("{width}{weight}{slant}{variant}");
        let style = style.trim_end();
        if style.is_empty() {
            format!("{}, {points}", self.family)
        } else {
            format!("{}, {style} {points}", self.family)
        }
    }

    const fn _weight_name(&self) -> &'static str {
        match self._weight {
            0..=19 => "Thin ",
            20..=44 => "Ultra-Light ",
            45..=52 => "Light ",
            53..=65 => "Semi-Light ",
            66..=77 => "Book ",
            90..=139 => "Medium ",
            140..=189 => "Semi-Bold ",
            190..=202 => "Bold ",
            203..=207 => "Ultra-Bold ",
            208..=212 => "Heavy ",
            213.. => "Ultra-Heavy ",
            _ => "",
        }
    }

    const fn _width_name(&self) -> &'static str {
        match self._width {
            0..=56 => "Ultra-Condensed ",
            57..=69 => "Extra-Condensed ",
            70..=81 => "Condensed ",
            82..=93 => "Semi-Condensed ",
            107..=119 => "Semi-Expanded ",
            120..=137 => "Expanded ",
            138..=174 => "Extra-Expanded ",
            175.. => "Ultra-Expanded ",
            _ => "",
        }
    }

    const fn _slant_name(&self) -> &'static str {
        match self._slant {
            100 => "Italic ",
            110 => "Oblique ",
            _ => "",
        }
    }
}

// variable and bitmap faces are skipped, they can't be set by family name
fn _read(command: &mut Command) -> Result<Vec<Face>, system::Error> {
    let output = system::output(command)?;
    Ok(output
        .split(|byte| *byte == 0x1e)
        .filter_map(_parse)
        .collect())
}

fn _parse(record: &[u8]) -> Option<Face> {
    let mut fields = record.splitn(9, |byte| *byte == 0x1f);
    let family = std::str::from_utf8(fields.next()?).ok()?;
    let style = std::str::from_utf8(fields.next()?).ok()?;
    let index = _number(fields.next()?)?;
    let weight = _number(fields.next()?)?;
    let width = _number(fields.next()?)?;
    let slant = _number(fields.next()?)?;
    let variable = fields.next()?;
    let scalable = fields.next()?;
    let file = fields.next()?;
    if variable == b"True"
        || scalable != b"True"
        || family.is_empty()
        || family.chars().any(char::is_control)
        || style.chars().any(char::is_control)
    {
        return None;
    }
    Some(Face {
        family: family.into(),
        style: style.into(),
        file: PathBuf::from(OsStr::from_bytes(file)),
        index,
        _weight: weight,
        _width: width,
        _slant: slant,
    })
}

fn _number<T: std::str::FromStr>(field: &[u8]) -> Option<T> {
    std::str::from_utf8(field)
        .ok()?
        .split(',')
        .next()?
        .parse()
        .ok()
}
