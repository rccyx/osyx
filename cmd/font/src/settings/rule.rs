use super::{
    Error, Target,
    error::{
        DuplicateMarkerSnafu, IncompleteSnafu, MissingMarkerSnafu,
        NoClosingSnafu, OffsetSnafu, RootSnafu, XmlSnafu,
    },
};
use quick_xml::{Reader, escape::escape, events::Event};
use snafu::{OptionExt, ResultExt, ensure};
use std::ops::Range;

#[cfg(test)]
#[path = "../../tests/unit/rule.rs"]
mod tests;

#[derive(Clone, Copy)]
pub struct FontRule<'a> {
    pub text: &'a str,
    pub target: Target,
    pub family: &'a str,
}

// where the managed rule and the root's closing tag sit in the file
struct Scanner {
    _start_marker: String,
    _end_marker: String,
    _begin: Option<usize>,
    _prior: Option<Range<usize>>,
    _root_end: Option<(usize, bool)>,
    _depth: usize,
}

#[derive(Clone, Copy)]
enum Kind {
    Start,
    End,
    Empty,
    Comment,
    Other,
}

// one XML event with its byte span in the source text
#[derive(Clone, Copy)]
struct Mark<'a> {
    kind: Kind,
    bytes: &'a [u8],
    before: usize,
    after: usize,
}

#[derive(Clone, Copy)]
struct Offsets {
    before: usize,
    after: usize,
}

// the managed rule is replaced in place, or added before the root closes
pub fn edit(rule: FontRule<'_>) -> Result<String, Error> {
    let FontRule {
        text,
        target,
        family,
    } = rule;
    let generic = target.label();
    let scanner = Scanner::_scan(text, generic)?;
    let (end, empty) = scanner._root_end.context(NoClosingSnafu)?;
    let rule = format!(
        "<!--{}-->\n  \
         <match target=\"pattern\">\n    \
         <test name=\"family\" qual=\"any\">\
         <string>{generic}</string></test>\n    \
         <edit name=\"family\" mode=\"prepend_first\" binding=\"strong\">\
         <string>{}</string></edit>\n  \
         </match>\n  \
         <!--{}-->",
        scanner._start_marker,
        escape(family),
        scanner._end_marker,
    );
    let mut result = text.to_owned();
    if let Some(range) = scanner._prior {
        result.replace_range(range, &rule);
    } else if empty {
        result.replace_range(
            end.saturating_sub(2)..end,
            &format!(">\n  {rule}\n</fontconfig>"),
        );
    } else {
        result.insert_str(end, &format!("  {rule}\n"));
    }
    Ok(result)
}

impl Scanner {
    fn _scan(text: &str, generic: &str) -> Result<Self, Error> {
        let mut scanner = Self {
            _start_marker: format!(" cmd font {generic} "),
            _end_marker: format!(" /cmd font {generic} "),
            _begin: None,
            _prior: None,
            _root_end: None,
            _depth: 0,
        };
        let mut parser = Reader::from_str(text);
        while let Some((event, offsets)) = _next(&mut parser)? {
            scanner._visit(_mark(&event, offsets))?;
        }
        ensure!(
            scanner._begin.is_none() && scanner._depth == 0,
            IncompleteSnafu
        );
        Ok(scanner)
    }

    fn _visit(&mut self, mark: Mark<'_>) -> Result<(), Error> {
        let depth = self._depth;
        match mark.kind {
            Kind::Start => self._open(mark.bytes)?,
            Kind::End => self._close(mark.before),
            Kind::Empty if depth == 0 => self._root(mark)?,
            Kind::Comment if depth == 1 => self._comment(mark)?,
            _ => (),
        }
        Ok(())
    }

    fn _open(&mut self, name: &[u8]) -> Result<(), Error> {
        let root = name == b"fontconfig" && self._root_end.is_none();
        ensure!(self._depth != 0 || root, RootSnafu);
        self._depth = self._depth.saturating_add(1);
        Ok(())
    }

    const fn _close(&mut self, before: usize) {
        self._depth = self._depth.saturating_sub(1);
        if self._depth == 0 {
            self._root_end = Some((before, false));
        }
    }

    fn _root(&mut self, mark: Mark<'_>) -> Result<(), Error> {
        let root =
            mark.bytes == b"fontconfig" && self._root_end.is_none();
        ensure!(root, RootSnafu);
        self._root_end = Some((mark.after, true));
        Ok(())
    }

    fn _comment(&mut self, mark: Mark<'_>) -> Result<(), Error> {
        if mark.bytes == self._start_marker.as_bytes() {
            let fresh =
                self._begin.is_none() && self._prior.is_none();
            ensure!(fresh, DuplicateMarkerSnafu);
            self._begin = Some(mark.before);
        } else if mark.bytes == self._end_marker.as_bytes() {
            let begin =
                self._begin.take().context(MissingMarkerSnafu)?;
            self._prior = Some(begin..mark.after);
        }
        Ok(())
    }
}

// reads one event with the offsets around it, None once the text ends
fn _next<'a>(
    parser: &mut Reader<&'a [u8]>,
) -> Result<Option<(Event<'a>, Offsets)>, Error> {
    let before = _offset(parser.buffer_position())?;
    let event = parser.read_event().context(XmlSnafu)?;
    let after = _offset(parser.buffer_position())?;
    let more = !matches!(event, Event::Eof);
    Ok(more.then_some((event, Offsets { before, after })))
}

fn _mark<'a>(event: &'a Event<'_>, offsets: Offsets) -> Mark<'a> {
    let kind = match event {
        Event::Start(_) => Kind::Start,
        Event::End(_) => Kind::End,
        Event::Empty(_) => Kind::Empty,
        Event::Comment(_) => Kind::Comment,
        _ => Kind::Other,
    };
    let bytes: &[u8] = match event {
        Event::Start(tag) | Event::Empty(tag) => {
            tag.name().into_inner()
        }
        Event::Comment(text) => text,
        _ => &[],
    };
    Mark {
        kind,
        bytes,
        before: offsets.before,
        after: offsets.after,
    }
}

fn _offset(position: u64) -> Result<usize, Error> {
    usize::try_from(position).context(OffsetSnafu)
}
