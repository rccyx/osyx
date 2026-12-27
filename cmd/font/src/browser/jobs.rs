use super::{Error, files::Files};
use crate::{
    catalog::{self, Face},
    import, settings, system,
};
use std::{
    path::PathBuf,
    process::Command,
    sync::mpsc::{self, Receiver},
    thread,
};

pub(super) enum Job {
    Catalog,
    Refresh,
    Defaults,
    Files,
    Directory(Files, PathBuf),
    Import(Vec<PathBuf>),
    Prepare(Face, settings::Target, u16),
    Apply(Review),
}

pub(super) enum Review {
    Settings(settings::Plan),
    Import(import::Plan),
}

pub(super) enum Report {
    Catalog(Catalog),
    Defaults(Vec<String>),
    Files(Files),
    Review(Review),
    Applied(String),
}

pub(super) struct Catalog {
    pub faces: Vec<Face>,
    pub installed: Vec<PathBuf>,
    pub refreshed: bool,
}

pub(super) fn start(job: Job) -> Receiver<Result<Report, Error>> {
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        let _sent = send.send(_execute(job));
    });
    receive
}

impl Review {
    pub(super) fn text(&self) -> String {
        match self {
            Self::Settings(plan) => plan.review.clone(),
            Self::Import(plan) => plan.review(),
        }
    }
}

fn _execute(job: Job) -> Result<Report, Error> {
    match job {
        Job::Catalog => _catalog(false),
        Job::Refresh => _catalog(true),
        Job::Defaults => Ok(Report::Defaults(settings::read())),
        Job::Files => Ok(Report::Files(Files::open()?)),
        Job::Directory(mut files, path) => {
            files.enter(path)?;
            Ok(Report::Files(files))
        }
        Job::Import(paths) => Ok(Report::Review(Review::Import(
            import::Plan::inspect(&paths)?,
        ))),
        Job::Prepare(face, target, points) => {
            let setting = settings::FontSetting {
                face: &face,
                target,
                points,
            };
            let plan = settings::Plan::prepare(setting)?;
            Ok(Report::Review(Review::Settings(plan)))
        }
        Job::Apply(Review::Settings(plan)) => {
            Ok(Report::Applied(plan.apply()?))
        }
        Job::Apply(Review::Import(plan)) => {
            let installed = plan.install()?;
            Ok(Report::Catalog(Catalog {
                faces: installed.catalog,
                installed: installed.files,
                refreshed: false,
            }))
        }
    }
}

fn _catalog(refreshed: bool) -> Result<Report, Error> {
    if refreshed {
        system::output(Command::new("fc-cache").arg("-f"))?;
    }
    Ok(Report::Catalog(Catalog {
        faces: catalog::list()?,
        installed: Vec::new(),
        refreshed,
    }))
}
