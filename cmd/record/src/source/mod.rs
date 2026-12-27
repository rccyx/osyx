mod error;

pub use error::{Error, FrameError};

use crate::{
    capture::{self, Capture},
    geometry::Rect,
    media::{Picture, Pixels},
    portal, region, report,
};
use error::PortalSnafu;
use snafu::ResultExt;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{SyncSender, TrySendError},
};

pub struct Feed<'a> {
    pub stop: &'a AtomicBool,
    pub tx: SyncSender<Pixels>,
    pub region: bool,
}

pub struct Sender<'a> {
    pub stop: &'a AtomicBool,
    _tx: SyncSender<Pixels>,
    _region: bool,
    _crop: Option<Rect>,
    _output: Option<u32>,
}

pub fn run(feed: Feed<'_>) -> Result<(), Error> {
    let sender = Sender::new(feed);
    let capture = match _direct(sender.stop) {
        Ok(Some(capture)) => capture,
        Ok(None) => return Ok(()),
        Err(error) if sender.stop.load(Ordering::Relaxed) => {
            // the recording was already stopping, so the failure
            // changes nothing and only lands in the log
            eprintln!("capture cancelled: {}", report::chain(&error));
            return Ok(());
        }
        Err(direct) => {
            eprintln!(
                "direct capture unavailable, trying the screen cast \
                 portal: {}",
                report::chain(&direct)
            );
            let direct = Box::new(direct);
            return portal::run(sender)
                .context(PortalSnafu { direct });
        }
    };
    _stream(capture, sender)
}

impl<'a> Sender<'a> {
    fn new(feed: Feed<'a>) -> Self {
        let Feed { stop, tx, region } = feed;
        Self {
            stop,
            _tx: tx,
            _region: region,
            _crop: None,
            _output: None,
        }
    }

    pub fn frame(
        &mut self,
        picture: Picture<'_>,
    ) -> Result<bool, FrameError> {
        if self.stop.load(Ordering::Relaxed) {
            return Ok(false);
        }
        if self._region && self._crop.is_none() {
            return self._select(picture);
        }
        match self._tx.try_send(picture.pixels(self._crop)?) {
            // a full channel means the encoder is behind, so this frame
            // is dropped
            Ok(()) | Err(TrySendError::Full(_)) => Ok(true),
            Err(TrySendError::Disconnected(_)) => Ok(false),
        }
    }

    fn _select(
        &mut self,
        picture: Picture<'_>,
    ) -> Result<bool, FrameError> {
        let preview = picture.pixels(None)?;
        let pick = region::Pick {
            pixels: &preview,
            output: self._output,
            stop: self.stop,
        };
        let Some(crop) = region::pick(pick)? else {
            self.stop.store(true, Ordering::Relaxed);
            return Ok(false);
        };
        self._crop = Some(crop);
        // the preview is frozen, so encoding starts with the next frame
        Ok(true)
    }
}

fn _direct(
    stop: &AtomicBool,
) -> Result<Option<Capture<'_>>, capture::Error> {
    let Some(mut capture) = Capture::open(stop)? else {
        return Ok(None);
    };
    let ready = capture.next()?;
    Ok(ready.then_some(capture))
}

fn _stream(
    mut capture: Capture<'_>,
    mut sender: Sender<'_>,
) -> Result<(), Error> {
    sender._output = capture.output_id();
    loop {
        let frame = capture.frame()?;
        let picture = Picture {
            layout: frame.layout,
            bytes: frame.bytes,
        };
        if !sender.frame(picture)? {
            return Ok(());
        }
        if !capture.next()? {
            return Ok(());
        }
    }
}
