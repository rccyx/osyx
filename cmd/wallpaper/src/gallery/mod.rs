mod error;
mod geometry;
mod images;
mod job;
mod state;
mod view;

use error::{PollSnafu, SizeSnafu, WorkerSnafu};
use geometry::Geometry;
use images::{Images, PreviewKeys, ThumbnailQueue};
use job::{Job, Report};
use ratatui::{
    crossterm::{event::Event, terminal::size},
    layout::Rect,
};
use snafu::ResultExt;
use state::{Action, GalleryInput, State};
use std::{
    path::PathBuf,
    sync::mpsc::{Receiver, TryRecvError},
    time::Duration,
};
use tui::{Input, Session, graphics::Graphics};

pub use error::Error;

struct Gallery {
    _session: Session,
    _graphics: Graphics,
    _layout: Geometry,
    _images: Images,
    _state: State,
    _work: Option<Receiver<Result<Report, Error>>>,
    _dirty: bool,
}

pub fn run(root: PathBuf) -> Result<(), Error> {
    let mut gallery = Gallery::_open(root)?;
    loop {
        gallery._collect()?;
        gallery._redraw()?;
        let Some(event) = tui::poll_event(Duration::from_millis(30))
            .context(PollSnafu)?
        else {
            continue;
        };
        if gallery._handle(event) {
            return Ok(());
        }
    }
}

impl Gallery {
    fn _open(root: PathBuf) -> Result<Self, Error> {
        let session = Session::open(Input::Mouse)?;
        let graphics = Graphics::detect();
        let (width, height) = size().context(SizeSnafu)?;
        let layout =
            Geometry::new(Rect::new(0, 0, width, height), &graphics);
        let state = State::new(root);
        let work = Some(Job::Scan(state.root.clone()).start());
        Ok(Self {
            _session: session,
            _graphics: graphics,
            _layout: layout,
            _images: Images::new(),
            _state: state,
            _work: work,
            _dirty: true,
        })
    }

    fn _collect(&mut self) -> Result<(), Error> {
        let Some(job) = &self._work else {
            return Ok(());
        };
        let report = match job.try_recv() {
            Ok(report) => report,
            Err(TryRecvError::Empty) => return Ok(()),
            Err(TryRecvError::Disconnected) => {
                return WorkerSnafu.fail();
            }
        };
        self._work = None;
        if self._state.receive(report) {
            self._images.invalidate();
        }
        self._dirty = true;
        Ok(())
    }

    fn _redraw(&mut self) -> Result<(), Error> {
        self._state.position(&self._layout);
        let keys = self._state.image_keys(&self._layout);
        let next_row = self._state.next_row(&self._layout);
        self._dirty |= self._images.update(ThumbnailQueue {
            keys: &keys,
            next_row: &next_row,
        });
        if !self._dirty {
            return Ok(());
        }
        self._images.prepare(PreviewKeys {
            keys: &keys,
            graphics: &self._graphics,
        });
        let busy = self._work.is_some();
        let renderer = self._graphics.label();
        let (state, layout, images) =
            (&self._state, &self._layout, &mut self._images);
        self._session.draw(|frame, theme| {
            view::draw(
                frame,
                view::Scene {
                    state,
                    layout,
                    images,
                    theme,
                    renderer,
                    busy,
                },
            );
        })?;
        self._dirty = false;
        Ok(())
    }

    // a running job owns the gallery until it reports back
    fn _handle(&mut self, event: Event) -> bool {
        self._dirty = true;
        if let Event::Resize(width, height) = event {
            let area = Rect::new(0, 0, width, height);
            self._layout = Geometry::new(area, &self._graphics);
            return false;
        }
        if self._work.is_some() {
            return false;
        }
        let input = GalleryInput {
            event,
            layout: &self._layout,
        };
        match self._state.event(input) {
            Action::Continue => false,
            Action::Exit => true,
            Action::Work(job) => {
                self._work = Some(job.start());
                false
            }
        }
    }
}
