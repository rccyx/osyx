mod error;

use crate::library;
use error::{
    CacheHomeSnafu, ChangedSnafu, CreateDirSnafu, EncodeSnafu,
    EpochSnafu, InspectSnafu, NoParentSnafu, PersistSnafu,
    TemporarySnafu, UriSnafu,
};
use image::{
    DynamicImage, ImageFormat, ImageReader, imageops::FilterType,
};
use md5::{Digest, Md5};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    env,
    fs::{DirBuilder, File},
    io::{BufReader, Seek},
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use tempfile::NamedTempFile;
use url::Url;

pub use error::Error;

// what the freedesktop thumbnail spec records about the source image
struct Source {
    file: PathBuf,
    uri: String,
    mtime: String,
    size: String,
    cache: PathBuf,
}

#[derive(Clone, Copy)]
struct Encoding<'a> {
    source: &'a Source,
    image: &'a DynamicImage,
}

const EDGE: u32 = 256;

pub fn square(path: &Path) -> Result<DynamicImage, Error> {
    let source = Source::_read(path).ok();
    let cached = source.as_ref().and_then(_load);
    let thumbnail =
        cached.map_or_else(|| _create(path, source.as_ref()), Ok)?;
    Ok(thumbnail.resize_to_fill(192, 192, FilterType::Triangle))
}

impl Source {
    fn _read(path: &Path) -> Result<Self, Error> {
        let file = std::path::absolute(path)
            .context(InspectSnafu { path })?;
        let metadata =
            file.metadata().context(InspectSnafu { path })?;
        let uri = Url::from_file_path(&file)
            .ok()
            .context(UriSnafu { path })?;
        let filename = format!(
            "{}.png",
            hex::encode(Md5::digest(uri.as_str().as_bytes()))
        );
        let cache = _cache_home()
            .context(CacheHomeSnafu)?
            .join("thumbnails/large")
            .join(filename);
        let mtime = metadata
            .modified()
            .context(InspectSnafu { path })?
            .duration_since(UNIX_EPOCH)
            .context(EpochSnafu { path })?
            .as_secs()
            .to_string();
        Ok(Self {
            file,
            uri: uri.into(),
            mtime,
            size: metadata.len().to_string(),
            cache,
        })
    }
}

fn _load(source: &Source) -> Option<DynamicImage> {
    let mut file = BufReader::new(File::open(&source.cache).ok()?);
    if !_fresh(&mut file, source)? {
        return None;
    }
    file.rewind().ok()?;
    ImageReader::with_format(file, ImageFormat::Png)
        .decode()
        .ok()
}

fn _fresh(
    file: &mut BufReader<File>,
    source: &Source,
) -> Option<bool> {
    let reader = png::Decoder::new(file).read_info().ok()?;
    let info = reader.info();
    let (width, height) = info.size();
    Some(
        width <= EDGE
            && height <= EDGE
            && _matches_source(info, source),
    )
}

fn _matches_source(info: &png::Info<'_>, source: &Source) -> bool {
    let field = |key| {
        info.uncompressed_latin1_text
            .iter()
            .find(|chunk| chunk.keyword == key)
            .map(|chunk| chunk.text.as_str())
    };
    field("Thumb::URI") == Some(source.uri.as_str())
        && field("Thumb::MTime") == Some(source.mtime.as_str())
        && field("Thumb::Size").is_none_or(|size| size == source.size)
}

fn _create(
    path: &Path,
    source: Option<&Source>,
) -> Result<DynamicImage, Error> {
    let thumbnail =
        library::decode(path, EDGE)?.thumbnail(EDGE, EDGE);
    // the cache is a shortcut, so a failed save still shows the thumbnail
    if let Some(source) = source {
        let _saved = _save(source, &thumbnail);
    }
    Ok(thumbnail)
}

fn _save(source: &Source, image: &DynamicImage) -> Result<(), Error> {
    let path = &source.cache;
    let directory = path.parent().context(NoParentSnafu { path })?;
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(directory)
        .context(CreateDirSnafu { path: directory })?;
    let mut file = NamedTempFile::new_in(directory)
        .context(TemporarySnafu { path: directory })?;
    _encode(file.as_file_mut(), Encoding { source, image })
        .context(EncodeSnafu { path })?;
    let latest = Source::_read(&source.file)?;
    ensure!(
        latest.mtime == source.mtime && latest.size == source.size,
        ChangedSnafu { path: &source.file }
    );
    file.persist(path).context(PersistSnafu { path })?;
    Ok(())
}

fn _encode(
    file: &mut File,
    encoding: Encoding<'_>,
) -> Result<(), png::EncodingError> {
    let Encoding { source, image } = encoding;
    let pixels = image.to_rgba8();
    let mut encoder =
        png::Encoder::new(file, pixels.width(), pixels.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_compression(png::Compression::Fast);
    for (key, value) in [
        ("Thumb::URI", &source.uri),
        ("Thumb::MTime", &source.mtime),
        ("Thumb::Size", &source.size),
    ] {
        encoder.add_text_chunk(key.into(), value.clone())?;
    }
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()
}

fn _cache_home() -> Option<PathBuf> {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(|home| PathBuf::from(home).join(".cache"))
        })
}

#[cfg(test)]
#[path = "../../tests/unit/thumbnail.rs"]
mod tests;
