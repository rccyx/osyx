use super::{
    Error,
    error::{EncodingSnafu, ImageSnafu, PrepareSnafu},
    specimen::Specimen,
};
use crate::{catalog::Face, system};
use image::DynamicImage;
use quick_xml::escape::escape;
use snafu::ResultExt;
use std::{
    fs, io,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{self, Receiver},
    thread,
};
use tui::graphics::{Graphics, Raster};

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Request {
    pub face: Face,
    pub sample: String,
    pub points: u16,
}

#[derive(Default)]
pub(super) struct Preview {
    _current: Option<Request>,
    pub image: Option<Result<PreviewImage, Error>>,
}

pub(super) struct PreviewImage {
    pub protocol: Raster,
    pub note: Option<&'static str>,
}

struct Rendered {
    image: DynamicImage,
    note: Option<&'static str>,
}

pub(super) struct Report {
    request: Request,
    result: Result<Rendered, Error>,
}

pub(super) struct PreviewUpdate<'a> {
    pub report: Report,
    pub graphics: &'a Graphics,
}

pub(super) fn start(request: Request) -> Receiver<Report> {
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        let result = _render(&request);
        let _sent = send.send(Report { request, result });
    });
    receive
}

impl Preview {
    pub(super) fn invalidate(&mut self) {
        *self = Self::default();
    }

    pub(super) fn select(
        &mut self,
        request: Option<Request>,
    ) -> Option<Request> {
        if self._current == request {
            return None;
        }
        self.image = None;
        self._current.clone_from(&request);
        request
    }

    // a render for a face that's no longer selected gets dropped
    pub(super) fn receive(&mut self, update: PreviewUpdate<'_>) {
        let PreviewUpdate {
            report: Report { request, result },
            graphics,
        } = update;
        if self._current.as_ref() != Some(&request) {
            return;
        }
        self.image = Some(result.map(|rendered| PreviewImage {
            protocol: graphics.image(rendered.image),
            note: rendered.note,
        }));
    }
}

// a private Fontconfig sees only the selected face, so nothing falls back
fn _render(request: &Request) -> Result<Rendered, Error> {
    let directory = tempfile::tempdir().context(PrepareSnafu)?;
    let config = _isolate(&request.face, directory.path())
        .context(PrepareSnafu)?;
    let matching = system::output(
        Command::new("fc-list")
            .args(["-f", "%{index}\t%{charset}\n"])
            .env("FONTCONFIG_FILE", &config),
    )?;
    let coverage =
        str::from_utf8(&matching).context(EncodingSnafu)?;
    let specimen = Specimen::from_face(request, coverage)?;
    let image = directory.path().join("sample.png");
    system::output(
        Command::new("pango-view")
            .args([
                "--no-display",
                "--markup",
                "--margin=12",
                "--width=400",
                "--wrap=word-char",
                "--background=#16191e",
                "--foreground=#eeeef1",
            ])
            .arg(format!(
                "--font={}",
                request.face.description(request.points)
            ))
            .arg(format!("--text={}", specimen.markup))
            .arg("--output")
            .arg(&image)
            .env("FONTCONFIG_FILE", config),
    )?;
    Ok(Rendered {
        image: image::open(image).context(ImageSnafu)?,
        note: specimen.note,
    })
}

fn _isolate(face: &Face, root: &Path) -> io::Result<PathBuf> {
    let fonts = root.join("fonts");
    let cache = root.join("cache");
    fs::create_dir(&fonts)?;
    symlink(&face.file, fonts.join("preview"))?;
    let config = root.join("fonts.conf");
    fs::write(
        &config,
        format!(
            "<fontconfig><dir>{}</dir><cachedir>{}</cachedir><selectfont>\
             <acceptfont><pattern><patelt name=\"index\"><int>{}</int>\
             </patelt></pattern></acceptfont>\
             <rejectfont><pattern><patelt name=\"scalable\"><bool>true\
             </bool></patelt></pattern></rejectfont>\
             </selectfont></fontconfig>",
            escape(fonts.to_string_lossy()),
            escape(cache.to_string_lossy()),
            face.index,
        ),
    )?;
    Ok(config)
}
