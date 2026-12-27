use super::{
    Error,
    error::{
        CharsetSnafu, IsolateSnafu, MissingCoverageSnafu,
        NoCoverageSnafu, NoGlyphsSnafu,
    },
    preview::Request,
};
use crate::catalog::Face;
use quick_xml::escape::escape;
use snafu::{OptionExt, ResultExt, ensure};
use std::ops::RangeInclusive;

pub(super) struct Specimen {
    pub markup: String,
    pub note: Option<&'static str>,
}

const PROBE: &str = "Il1 O0  0123456789  ->  !=";

impl Specimen {
    // with fallback off, a glyph the face lacks would render as a box
    pub(super) fn from_face(
        request: &Request,
        matches: &str,
    ) -> Result<Self, Error> {
        let ranges = matches
            .lines()
            .map(|line| _coverage(line, &request.face))
            .collect::<Result<Vec<_>, _>>()?
            .concat();
        ensure!(!ranges.is_empty(), NoCoverageSnafu);
        let (sample, omitted) = _supported(&request.sample, &ranges);
        let (probe, omitted_probe) = _supported(PROBE, &ranges);
        let (sample, probe, note) = if sample.trim().is_empty() {
            let note = "Glyph sample · selected text unavailable in this face";
            (_gallery(&ranges)?, String::new(), Some(note))
        } else {
            let note =
                "Some sample characters are unavailable in this face";
            (
                sample,
                probe,
                (omitted || omitted_probe).then_some(note),
            )
        };
        let sample = escape(&sample);
        let probe = escape(&probe);
        let reading = request.points.saturating_add(5);
        let headline = request.points.saturating_add(17);
        let markup = format!(
            "<span fallback=\"false\">\
             <span size=\"{headline}pt\">{sample}</span>\n\n\
             <span size=\"{reading}pt\">{sample}</span>\n\n\
             {sample}\n{probe}</span>"
        );
        Ok(Self { markup, note })
    }
}

fn _coverage(
    line: &str,
    face: &Face,
) -> Result<Vec<RangeInclusive<u32>>, Error> {
    let (index, charset) =
        line.split_once('\t').context(MissingCoverageSnafu)?;
    ensure!(
        index == face.index.to_string(),
        IsolateSnafu {
            index: face.index,
            path: &face.file
        }
    );
    charset.split_whitespace().map(_parse).collect()
}

// joiners and variation selectors have no glyph but still shape the text
fn _supported(
    text: &str,
    ranges: &[RangeInclusive<u32>],
) -> (String, bool) {
    let keep = |glyph: char| {
        glyph.is_whitespace()
            || matches!(
                glyph,
                '\u{200c}'
                    | '\u{200d}'
                    | '\u{fe00}'..='\u{fe0f}'
                    | '\u{e0100}'..='\u{e01ef}'
            )
            || ranges
                .iter()
                .any(|range| range.contains(&u32::from(glyph)))
    };
    let kept: String =
        text.chars().filter(|glyph| keep(*glyph)).collect();
    let omitted = kept.len() != text.len();
    (kept, omitted)
}

fn _gallery(ranges: &[RangeInclusive<u32>]) -> Result<String, Error> {
    let glyphs = ranges
        .iter()
        .cloned()
        .flatten()
        .filter_map(char::from_u32)
        .filter(|glyph| !glyph.is_whitespace() && !glyph.is_control())
        .take(24)
        .map(|glyph| glyph.to_string())
        .collect::<Vec<_>>();
    ensure!(!glyphs.is_empty(), NoGlyphsSnafu);
    Ok(glyphs.join(" "))
}

fn _parse(token: &str) -> Result<RangeInclusive<u32>, Error> {
    let (first, last) =
        token.split_once('-').unwrap_or((token, token));
    let bound = |hex| {
        u32::from_str_radix(hex, 16).context(CharsetSnafu { token })
    };
    Ok(bound(first)?..=bound(last)?)
}
