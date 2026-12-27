mod error;

use error::{
    AvifSnafu, DecodeSnafu, DjpegSnafu, EntrySnafu, HomeSnafu,
    MagickSnafu, OpenSnafu, ReadDirSnafu,
};
use image::{
    DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits,
    imageops::FilterType,
};
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    env,
    ffi::{OsStr, OsString},
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Command,
};

pub use error::Error;

const MAX_EDGE: u32 = 16_384;

pub fn root() -> Result<PathBuf, Error> {
    if let Some(path) =
        env::var_os("WALLPAPER_DIR").filter(|path| !path.is_empty())
    {
        return Ok(PathBuf::from(path));
    }
    let home = env::var_os("HOME").context(HomeSnafu)?;
    Ok(PathBuf::from(home).join(".wallpapers"))
}

pub fn scan(root: &Path) -> Result<Vec<PathBuf>, Error> {
    let entries =
        fs::read_dir(root).context(ReadDirSnafu { path: root })?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.context(EntrySnafu { path: root })?;
        let path = entry.path();
        let hidden =
            entry.file_name().as_encoded_bytes().starts_with(b".");
        if !hidden && _supported(&path) && path.is_file() {
            files.push(path);
        }
    }
    files.sort_unstable();
    Ok(files)
}

pub fn name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    tui::escape_control(&name.to_string_lossy())
}

pub fn preview(path: &Path) -> Result<DynamicImage, Error> {
    Ok(decode(path, 1120)?.resize(1120, 850, FilterType::Triangle))
}

pub fn decode(path: &Path, edge: u32) -> Result<DynamicImage, Error> {
    if _has_extension(path, "avif") {
        return _decode_avif(path);
    }
    _decode_raster(path, edge)
}

fn _supported(path: &Path) -> bool {
    ["avif", "gif", "jpeg", "jpg", "png", "webp"]
        .iter()
        .any(|format| _has_extension(path, format))
}

fn _has_extension(path: &Path, format: &str) -> bool {
    path.extension().and_then(OsStr::to_str).is_some_and(
        |extension| extension.eq_ignore_ascii_case(format),
    )
}

fn _decode_raster(
    path: &Path,
    edge: u32,
) -> Result<DynamicImage, Error> {
    let mut reader = ImageReader::open(path)
        .context(OpenSnafu { path })?
        .with_guessed_format()
        .context(OpenSnafu { path })?;
    let jpeg = reader.format() == Some(ImageFormat::Jpeg);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_EDGE);
    limits.max_image_height = Some(MAX_EDGE);
    reader.limits(limits);
    let mut decoder =
        reader.into_decoder().context(DecodeSnafu { path })?;
    let orientation =
        decoder.orientation().context(DecodeSnafu { path })?;
    let (width, height) = decoder.dimensions();
    let mut pixels = if jpeg
        && let Some(image) =
            _scaled_jpeg(path, _jpeg_scale(width.max(height), edge))?
    {
        image
    } else {
        DynamicImage::from_decoder(decoder)
            .context(DecodeSnafu { path })?
    };
    pixels.apply_orientation(orientation);
    Ok(pixels)
}

fn _jpeg_scale(length: u32, edge: u32) -> &'static str {
    [("1/8", 8), ("1/4", 4), ("1/2", 2), ("1/1", 1)]
        .into_iter()
        .find(|(_, divisor)| length.div_ceil(*divisor) >= edge)
        .map_or("1/1", |(scale, _)| scale)
}

// djpeg scales while decoding, and a missing or failing djpeg falls back
// to the full decoder
fn _scaled_jpeg(
    path: &Path,
    scale: &str,
) -> Result<Option<DynamicImage>, Error> {
    let file = fs::File::open(path).context(OpenSnafu { path })?;
    let result = Command::new("djpeg")
        .args(["-rgb", "-pnm", "-scale", scale])
        .stdin(file)
        .output();
    let output = match result {
        Ok(output) if output.status.success() => output,
        Ok(_) => return Ok(None),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(error) => return Err(error).context(DjpegSnafu),
    };
    let image = image::load_from_memory_with_format(
        &output.stdout,
        ImageFormat::Pnm,
    )
    .context(DecodeSnafu { path })?;
    Ok(Some(image))
}

fn _decode_avif(path: &Path) -> Result<DynamicImage, Error> {
    let file = path.canonicalize().context(OpenSnafu { path })?;
    let mut source = OsString::from("avif:");
    source.push(file);
    let output = Command::new("magick")
        .args([
            "-limit", "width", "16384", "-limit", "height", "16384",
        ])
        .arg(source)
        .args(["-resize", "1120x850>", "png:-"])
        .output()
        .context(MagickSnafu)?;
    ensure!(
        output.status.success(),
        AvifSnafu {
            path,
            stderr: String::from_utf8_lossy(&output.stderr).trim(),
        }
    );
    image::load_from_memory_with_format(
        &output.stdout,
        ImageFormat::Png,
    )
    .context(DecodeSnafu { path })
}
