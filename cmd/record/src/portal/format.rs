use super::error::{Error, SerializeSnafu};
use ::pipewire::spa;
use snafu::ResultExt;
use spa::{
    param::{
        ParamType,
        format::{FormatProperties, MediaSubtype, MediaType},
        video::VideoFormat,
    },
    pod::{Property, property},
};
use std::io::Cursor;

// the formats offered to the portal, which picks one of them
pub(super) fn pod() -> Result<Vec<u8>, Error> {
    let object = spa::pod::object!(
        spa::utils::SpaTypes::ObjectParamFormat,
        ParamType::EnumFormat,
        property!(FormatProperties::MediaType, Id, MediaType::Video),
        property!(
            FormatProperties::MediaSubtype,
            Id,
            MediaSubtype::Raw
        ),
        _pixel_formats(),
        _sizes(),
        _rates(),
    );
    let (bytes, _) = spa::pod::serialize::PodSerializer::serialize(
        Cursor::new(Vec::new()),
        &spa::pod::Value::Object(object),
    )
    .context(SerializeSnafu)?;
    Ok(bytes.into_inner())
}

// BGRx comes first twice because the first entry is the default
fn _pixel_formats() -> Property {
    property!(
        FormatProperties::VideoFormat,
        Choice,
        Enum,
        Id,
        VideoFormat::BGRx,
        VideoFormat::BGRx,
        VideoFormat::BGRA,
        VideoFormat::RGBx,
        VideoFormat::RGBA
    )
}

fn _sizes() -> Property {
    property!(
        FormatProperties::VideoSize,
        Choice,
        Range,
        Rectangle,
        spa::utils::Rectangle {
            width: 1920,
            height: 1080
        },
        spa::utils::Rectangle {
            width: 1,
            height: 1
        },
        spa::utils::Rectangle {
            width: 16384,
            height: 16384
        }
    )
}

fn _rates() -> Property {
    property!(
        FormatProperties::VideoFramerate,
        Choice,
        Range,
        Fraction,
        spa::utils::Fraction { num: 60, denom: 1 },
        spa::utils::Fraction { num: 0, denom: 1 },
        spa::utils::Fraction {
            num: 1000,
            denom: 1
        }
    )
}
