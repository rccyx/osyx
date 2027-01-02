use super::Error;
use crate::{awww, library};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread,
};

pub enum Job {
    Scan(PathBuf),
    Apply(PathBuf),
}

pub enum Report {
    Scanned(Vec<PathBuf>),
    Applied(PathBuf),
}

impl Job {
    pub fn start(self) -> Receiver<Result<Report, Error>> {
        let (send, receive) = mpsc::channel();
        thread::spawn(move || {
            // the gallery may have quit, and then nobody's listening
            let _sent = send.send(self._run());
        });
        receive
    }

    fn _run(self) -> Result<Report, Error> {
        match self {
            Self::Scan(path) => {
                Ok(Report::Scanned(library::scan(&path)?))
            }
            Self::Apply(path) => {
                awww::apply(&path)?;
                Ok(Report::Applied(path))
            }
        }
    }
}
