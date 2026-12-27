use crate::{
    filesystem::{self, Snapshot},
    health::{self, Probe, Report},
};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread,
};

pub struct Observation {
    pub filesystem: Snapshot,
    pub health: Vec<Result<Report, health::Error>>,
}

pub struct Request {
    pub root: PathBuf,
    pub elevated: bool,
}

// health lines up with filesystem.devices(), one report per drive
pub fn observe(
    request: &Request,
) -> Result<Observation, filesystem::Error> {
    let filesystem = filesystem::read(&request.root)?;
    let health = filesystem
        .devices()
        .iter()
        .map(|device| {
            health::read(&Probe {
                device: &device.path,
                elevated: request.elevated,
            })
        })
        .collect();
    Ok(Observation { filesystem, health })
}

// a dropped receiver means the state that asked moved on, the reading
// has nowhere to go
pub fn start<T: Send + 'static>(
    read: impl FnOnce() -> T + Send + 'static,
) -> Receiver<T> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _sent = sender.send(read());
    });
    receiver
}
