use super::{
    _announce, _reply, TICK,
    error::{ClockSnafu, Error, FinalizeSnafu},
    selection,
    sound::{Close, Sound},
};
use crate::{
    cli::{Args, Resolution},
    config,
    media::{self, Frame, Media, Options, Pixels},
};
use snafu::{IntoError, ResultExt};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError},
    },
    thread,
    time::Instant,
};

#[derive(Clone, Copy)]
pub(super) struct Request<'a> {
    pub args: Args,
    pub stop: &'a AtomicBool,
    pub rx: &'a Receiver<Pixels>,
}

pub(super) struct Recording {
    pub path: PathBuf,
    pub interrupted: Option<Error>,
}

struct Session<'scope> {
    media: Media,
    audio: Option<Sound<'scope>>,
    clock: Instant,
    frame: Pixels,
    last_pts: i64,
}

#[derive(Clone, Copy)]
struct Input<'a> {
    stop: &'a AtomicBool,
    rx: &'a Receiver<Pixels>,
}

// a still screen sends no frames, so the last one repeats this often
const KEEPALIVE_MS: i64 = 1000;

pub(super) fn run(
    request: Request<'_>,
) -> Result<Option<Recording>, Error> {
    let Request { args, stop, rx } = request;
    let input = Input { stop, rx };
    let Some(first) = _first(input) else {
        return Ok(None);
    };
    let options = selection::options(args)?;
    let path = config::destination()?;
    let media = Media::open(Options {
        path: &path,
        size: first.size,
        height: args.res.map(Resolution::height),
        audio: options.is_some(),
    })?;
    thread::scope(|scope| {
        let audio = options
            .map(|options| Sound::start(scope, options))
            .transpose()?;
        // newer frames may have queued up while audio started
        let frame = rx.try_iter().take(2).last().unwrap_or(first);
        let clock = audio
            .as_ref()
            .map_or_else(Instant::now, |sound| sound.started);
        let mut session = Session {
            media,
            audio,
            clock,
            frame,
            last_pts: 0,
        };
        session._video_at(0)?;
        _reply("ready")?;
        let notice = thread::spawn(|| {
            _announce("record", "screen recording started...");
        });
        let interrupted = session._record(input).err();
        let recording = session._finish(interrupted);
        if notice.join().is_err() {
            eprintln!("notification thread panicked");
        }
        recording.map(Some)
    })
}

fn _first(input: Input<'_>) -> Option<Pixels> {
    let Input { stop, rx } = input;
    while !stop.load(Ordering::Relaxed) {
        match rx.recv_timeout(TICK) {
            Ok(frame) => return Some(frame),
            Err(RecvTimeoutError::Timeout) => (),
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
    None
}

// an input failure must still flush the encoders and write the MP4
// trailer, so finalizing reports both failures when it fails too
fn _unfinished(
    source: media::Error,
    interrupted: Option<Error>,
) -> Error {
    let Some(interrupted) = interrupted else {
        return source.into();
    };
    FinalizeSnafu {
        interrupted: Box::new(interrupted),
    }
    .into_error(source)
}

impl Session<'_> {
    fn _record(&mut self, input: Input<'_>) -> Result<(), Error> {
        let Input { stop, rx } = input;
        while !stop.load(Ordering::Relaxed) {
            self._drain()?;
            match rx.recv_timeout(TICK) {
                Ok(next) => self._push(next)?,
                Err(RecvTimeoutError::Timeout) => self._idle()?,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
        }
        Ok(())
    }

    fn _drain(&mut self) -> Result<(), Error> {
        let Some(audio) = self.audio.as_mut() else {
            return Ok(());
        };
        audio.drain(&mut self.media)
    }

    fn _push(&mut self, next: Pixels) -> Result<(), Error> {
        self.frame = next;
        self._video()
    }

    fn _idle(&mut self) -> Result<(), Error> {
        if self._now()?.saturating_sub(self.last_pts) >= KEEPALIVE_MS
        {
            self._video()?;
        }
        Ok(())
    }

    fn _video(&mut self) -> Result<(), Error> {
        let now = self._now()?;
        if now > self.last_pts {
            self._video_at(now)?;
        }
        Ok(())
    }

    fn _video_at(&mut self, pts: i64) -> Result<(), Error> {
        self.media.video(Frame {
            pixels: &self.frame,
            pts,
        })?;
        self.last_pts = pts;
        Ok(())
    }

    fn _now(&self) -> Result<i64, Error> {
        i64::try_from(self.clock.elapsed().as_millis())
            .context(ClockSnafu)
    }

    fn _finish(
        mut self,
        interrupted: Option<Error>,
    ) -> Result<Recording, Error> {
        let mut interrupted = interrupted;
        let end = Instant::now();
        if let Err(error) = self._close_audio(end) {
            interrupted.get_or_insert(error);
        }
        // the last frame holds until the end so the video covers the
        // whole recording
        let last = i64::try_from(
            end.saturating_duration_since(self.clock).as_millis(),
        )
        .context(ClockSnafu)
        .map(|end| end.max(self.last_pts.saturating_add(1)))
        .and_then(|pts| self._video_at(pts));
        if let Err(error) = last {
            interrupted.get_or_insert(error);
        }
        match self.media.finish() {
            Ok(path) => Ok(Recording { path, interrupted }),
            Err(error) => Err(_unfinished(error, interrupted)),
        }
    }

    fn _close_audio(&mut self, end: Instant) -> Result<(), Error> {
        let Some(audio) = self.audio.take() else {
            return Ok(());
        };
        audio.finish(Close {
            media: &mut self.media,
            end,
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/encode.rs"]
mod tests;
