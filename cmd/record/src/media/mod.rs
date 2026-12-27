mod audio;
mod error;
mod pixels;
mod video;

pub use error::Error;
pub use pixels::{Picture, Pixels};
pub use video::Frame;

use crate::geometry::Size;
use error::{
    AudioDisabledSnafu, HeaderSnafu, InitSnafu, MissingStreamSnafu,
    OutputSnafu, ParentSnafu, PersistSnafu, ReceiveSnafu, SyncSnafu,
    TemporarySnafu, TrailerSnafu, WriteSnafu,
};
use ffmpeg_next as ff;
use snafu::{IntoError, OptionExt, ResultExt};
use std::{
    fs::File,
    path::{Path, PathBuf},
};

type Output = ff::format::context::Output;

pub struct Media {
    _output: Output,
    _video: video::Video,
    _audio: Option<audio::Audio>,
    _path: PathBuf,
    _temporary: tempfile::NamedTempFile,
}

#[derive(Clone, Copy)]
pub struct Options<'a> {
    pub path: &'a Path,
    pub size: Size,
    pub height: Option<u32>,
    pub audio: bool,
}

struct Packets<E> {
    receive: E,
    index: usize,
    time_base: ff::Rational,
}

impl Media {
    pub fn open(options: Options<'_>) -> Result<Self, Error> {
        let Options {
            path,
            size,
            height,
            audio,
        } = options;
        ff::init().context(InitSnafu)?;
        let parent = path.parent().context(ParentSnafu { path })?;
        let temporary = tempfile::Builder::new()
            .prefix(".record-")
            .suffix(".mp4")
            .tempfile_in(parent)
            .context(TemporarySnafu { path: parent })?;
        let mut output = ff::format::output(temporary.path())
            .context(OutputSnafu {
                path: temporary.path(),
            })?;
        let video = video::Video::open(
            &mut output,
            video::Options { size, height },
        )?;
        let audio = if audio {
            Some(audio::Audio::open(&mut output)?)
        } else {
            None
        };
        output.write_header().context(HeaderSnafu)?;
        Ok(Self {
            _output: output,
            _video: video,
            _audio: audio,
            _path: path.to_owned(),
            _temporary: temporary,
        })
    }

    pub fn video(&mut self, frame: Frame<'_>) -> Result<(), Error> {
        self._video.encode(frame)?;
        self._video.drain(&mut self._output)
    }

    pub fn audio(&mut self, samples: &[i16]) -> Result<(), Error> {
        let audio =
            self._audio.as_mut().context(AudioDisabledSnafu)?;
        audio.encode(samples)?;
        audio.drain(&mut self._output)
    }

    pub fn finish(mut self) -> Result<PathBuf, Error> {
        self._video.finish()?;
        self._video.drain(&mut self._output)?;
        if let Some(audio) = &mut self._audio {
            audio.finish()?;
            audio.drain(&mut self._output)?;
        }
        self._output.write_trailer().context(TrailerSnafu)?;
        drop(self._output);
        self._temporary.as_file().sync_all().context(SyncSnafu {
            path: self._temporary.path(),
        })?;
        // persist without overwriting another recording with the same
        // timestamp
        self._temporary
            .persist_noclobber(&self._path)
            .map_err(|error| error.error)
            .context(PersistSnafu { path: &self._path })?;
        let parent = self
            ._path
            .parent()
            .context(ParentSnafu { path: &self._path })?;
        File::open(parent)
            .and_then(|directory| directory.sync_all())
            .context(SyncSnafu { path: parent })?;
        Ok(self._path)
    }
}

fn _drain<E>(
    output: &mut Output,
    packets: Packets<E>,
) -> Result<(), Error>
where
    E: FnMut(&mut ff::Packet) -> Result<(), ff::Error>,
{
    let Packets {
        mut receive,
        index,
        time_base,
    } = packets;
    let base = output
        .stream(index)
        .context(MissingStreamSnafu { index })?
        .time_base();
    let mut encoded = ff::Packet::empty();
    loop {
        match receive(&mut encoded) {
            Ok(()) => {
                encoded.set_stream(index);
                encoded.rescale_ts(time_base, base);
                encoded
                    .write_interleaved(output)
                    .context(WriteSnafu)?;
            }
            Err(
                ff::Error::Eof
                | ff::Error::Other {
                    errno: ff::error::EAGAIN,
                },
            ) => return Ok(()),
            Err(error) => return Err(ReceiveSnafu.into_error(error)),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/media.rs"]
mod tests;
