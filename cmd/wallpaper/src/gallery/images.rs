use super::Error;
use crate::{library, thumbnail};
use image::DynamicImage;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
};
use tui::graphics::{Graphics, Raster};

#[derive(Clone, Hash, PartialEq, Eq)]
pub(super) enum Key {
    Tile(PathBuf),
    Preview(PathBuf),
}

type Decoded = Result<DynamicImage, Error>;

struct Entry {
    key: Key,
    decoded: Decoded,
}

struct Report {
    request: Request,
    result: Decoded,
}

#[derive(Clone, Hash, PartialEq, Eq)]
struct Request {
    generation: u64,
    key: Key,
}

pub(super) struct Images {
    _sender: Sender<Report>,
    _receiver: Receiver<Report>,
    _running: HashSet<Request>,
    _cache: VecDeque<Entry>,
    _visible: HashMap<Key, Raster>,
    _generation: u64,
}

pub(super) enum Content<'a> {
    Raster(&'a mut Raster),
    Failed(&'a Error),
    Loading,
}

#[derive(Clone, Copy)]
pub struct ThumbnailQueue<'a> {
    pub keys: &'a [Key],
    pub next_row: &'a [Key],
}

#[derive(Clone, Copy)]
pub struct PreviewKeys<'a> {
    pub keys: &'a [Key],
    pub graphics: &'a Graphics,
}

#[derive(Clone, Copy)]
struct Show<'a> {
    key: &'a Key,
    graphics: &'a Graphics,
}

const THUMBNAIL_WORKERS: usize = 4;

const CACHE_SIZE: usize = 72;

impl Images {
    pub(super) fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            _sender: sender,
            _receiver: receiver,
            _running: HashSet::new(),
            _cache: VecDeque::new(),
            _visible: HashMap::new(),
            _generation: 0,
        }
    }

    pub(super) fn invalidate(&mut self) {
        self._generation = self._generation.wrapping_add(1);
        self._cache.clear();
        self._visible.clear();
    }

    pub(super) fn update(
        &mut self,
        thumbnail_queue: ThumbnailQueue<'_>,
    ) -> bool {
        let ThumbnailQueue { keys, next_row } = thumbnail_queue;
        self._visible.retain(|key, _| keys.contains(key));
        let mut dirty = false;
        while let Ok(report) = self._receiver.try_recv() {
            dirty |= self._receive(report);
        }
        for key in keys.iter().chain(next_row) {
            self._request(key);
        }
        while self._cache.len() > CACHE_SIZE {
            self._cache.pop_front();
        }
        dirty
    }

    pub(super) fn get(&mut self, key: &Key) -> Content<'_> {
        if let Some(raster) = self._visible.get_mut(key) {
            return Content::Raster(raster);
        }
        let cached =
            self._cache.iter().find(|entry| entry.key == *key);
        if let Some(Entry {
            decoded: Err(error),
            ..
        }) = cached
        {
            return Content::Failed(error);
        }
        Content::Loading
    }

    pub(super) fn prepare(&mut self, preview_keys: PreviewKeys<'_>) {
        let PreviewKeys { keys, graphics } = preview_keys;
        for key in keys {
            self._show(Show { key, graphics });
        }
    }

    // a stale generation belongs to a gallery that's since been rescanned
    fn _receive(&mut self, report: Report) -> bool {
        let Report { request, result } = report;
        self._running.remove(&request);
        if request.generation != self._generation {
            return false;
        }
        // only the latest preview is worth keeping
        if matches!(request.key, Key::Preview(_)) {
            self._cache
                .retain(|old| !matches!(old.key, Key::Preview(_)));
        }
        self._cache.push_back(Entry {
            key: request.key,
            decoded: result,
        });
        true
    }

    // a shown entry moves to the back so the cache evicts it last
    fn _show(&mut self, show: Show<'_>) {
        let Show { key, graphics } = show;
        if self._visible.contains_key(key) {
            return;
        }
        let Some(position) =
            self._cache.iter().position(|entry| entry.key == *key)
        else {
            return;
        };
        let Some(entry) = self._cache.remove(position) else {
            return;
        };
        if let Ok(pixels) = &entry.decoded {
            self._visible.insert(
                entry.key.clone(),
                graphics.image(pixels.clone()),
            );
        }
        self._cache.push_back(entry);
    }

    fn _worker_available(&self, key: &Key) -> bool {
        let preview = matches!(key, Key::Preview(_));
        let running = self
            ._running
            .iter()
            .filter(|request| {
                matches!(request.key, Key::Preview(_)) == preview
            })
            .count();
        running < if preview { 1 } else { THUMBNAIL_WORKERS }
    }

    fn _request(&mut self, key: &Key) {
        if !self._worker_available(key)
            || self._visible.contains_key(key)
            || self._cache.iter().any(|entry| entry.key == *key)
        {
            return;
        }
        let request = Request {
            generation: self._generation,
            key: key.clone(),
        };
        if !self._running.insert(request.clone()) {
            return;
        }
        let sender = self._sender.clone();
        thread::spawn(move || {
            let result = _decode(&request.key);
            // the gallery may have quit, and then nobody's listening
            let _sent = sender.send(Report { request, result });
        });
    }
}

fn _decode(key: &Key) -> Decoded {
    match key {
        Key::Tile(path) => Ok(thumbnail::square(path)?),
        Key::Preview(path) => Ok(library::preview(path)?),
    }
}
