use super::{
    _drain, Output, Packets, Pixels,
    error::{
        CodecSnafu, EncoderSnafu, Error, EvenSnafu, OverflowSnafu,
        RangeSnafu, ResizedSnafu, ScaleSnafu, ScalerSnafu, SendSnafu,
        StreamSnafu, StrideSnafu,
    },
};
use crate::geometry::Size;
use ff::{format::Pixel, software::scaling};
use ffmpeg_next as ff;
use snafu::{OptionExt, ResultExt, ensure};

#[derive(Clone, Copy)]
pub struct Options {
    pub size: Size,
    pub height: Option<u32>,
}

#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub pixels: &'a Pixels,
    pub pts: i64,
}

pub struct Video {
    _encoder: ff::encoder::Video,
    _index: usize,
    _size: Size,
    _encoded: Size,
    _scaler: Option<Scaler>,
}

// converts captured BGRA or RGBA frames into the encoder's YUV size
struct Scaler {
    _format: Pixel,
    _source: ff::frame::Video,
    _context: scaling::Context,
    _target: Size,
}

#[derive(Clone, Copy)]
struct Conversion {
    format: Pixel,
    from: Size,
    to: Size,
}

const CODEC: &str = "libx264";
const TIME_BASE: ff::Rational = ff::Rational(1, 1000);

impl Video {
    pub fn open(
        output: &mut Output,
        options: Options,
    ) -> Result<Self, Error> {
        let Options { size, height } = options;
        let target = _even(size.fit_height(height)?)?;
        let codec = ff::encoder::find_by_name(CODEC)
            .context(CodecSnafu { codec: CODEC })?;
        let mut context =
            ff::codec::context::Context::new_with_codec(codec)
                .encoder()
                .video()
                .context(EncoderSnafu { codec: CODEC })?;
        context.set_width(target.width);
        context.set_height(target.height);
        context.set_format(Pixel::YUV420P);
        context.set_time_base(TIME_BASE);
        context.set_frame_rate(Some(ff::Rational(60, 1)));
        if output
            .format()
            .flags()
            .contains(ff::format::Flags::GLOBAL_HEADER)
        {
            context.set_flags(ff::codec::Flags::GLOBAL_HEADER);
        }
        let mut settings = ff::Dictionary::new();
        settings.set("preset", "veryfast");
        settings.set("crf", "16");
        settings.set("tune", "zerolatency");
        let encoder = context
            .open_with(settings)
            .context(EncoderSnafu { codec: CODEC })?;
        let mut stream = output
            .add_stream(codec)
            .context(StreamSnafu { codec: CODEC })?;
        stream.set_parameters(&encoder);
        stream.set_time_base(TIME_BASE);
        Ok(Self {
            _encoder: encoder,
            _index: stream.index(),
            _size: size,
            _encoded: target,
            _scaler: None,
        })
    }

    pub fn encode(&mut self, frame: Frame<'_>) -> Result<(), Error> {
        let Frame { pixels, pts } = frame;
        ensure!(pixels.size == self._size, ResizedSnafu);
        let format = if pixels.rgba {
            Pixel::RGBA
        } else {
            Pixel::BGRA
        };
        let mut converted = self._scaler(format)?._convert(pixels)?;
        converted.set_pts(Some(pts));
        self._encoder.send_frame(&converted).context(SendSnafu)
    }

    pub fn finish(&mut self) -> Result<(), Error> {
        self._encoder.send_eof().context(SendSnafu)
    }

    pub fn drain(
        &mut self,
        output: &mut Output,
    ) -> Result<(), Error> {
        _drain(
            output,
            Packets {
                receive: |packet: &mut ff::Packet| {
                    self._encoder.receive_packet(packet)
                },
                index: self._index,
                time_base: TIME_BASE,
            },
        )
    }

    fn _scaler(
        &mut self,
        format: Pixel,
    ) -> Result<&mut Scaler, Error> {
        let reusable = self
            ._scaler
            .take()
            .filter(|scaler| scaler._format == format);
        let scaler = match reusable {
            Some(scaler) => scaler,
            None => Scaler::new(Conversion {
                format,
                from: self._size,
                to: self._encoded,
            })?,
        };
        Ok(self._scaler.insert(scaler))
    }
}

impl Scaler {
    fn new(conversion: Conversion) -> Result<Self, Error> {
        let Conversion { format, from, to } = conversion;
        let context = scaling::Context::get(
            format,
            from.width,
            from.height,
            Pixel::YUV420P,
            to.width,
            to.height,
            scaling::Flags::LANCZOS,
        )
        .context(ScalerSnafu)?;
        Ok(Self {
            _format: format,
            _source: ff::frame::Video::new(
                format,
                from.width,
                from.height,
            ),
            _context: context,
            _target: to,
        })
    }

    fn _convert(
        &mut self,
        pixels: &Pixels,
    ) -> Result<ff::frame::Video, Error> {
        let row = usize::try_from(pixels.size.width)
            .context(RangeSnafu)?
            .checked_mul(4)
            .context(OverflowSnafu)?;
        let stride = self._source.stride(0);
        let rows = self._source.data_mut(0).chunks_mut(stride);
        for (target, bytes) in
            rows.zip(pixels.bytes.chunks_exact(row))
        {
            target
                .get_mut(..row)
                .context(StrideSnafu)?
                .copy_from_slice(bytes);
        }
        let mut converted = ff::frame::Video::new(
            Pixel::YUV420P,
            self._target.width,
            self._target.height,
        );
        self._context
            .run(&self._source, &mut converted)
            .context(ScaleSnafu)?;
        Ok(converted)
    }
}

// libx264 needs even dimensions for 4:2:0 chroma
fn _even(size: Size) -> Result<Size, Error> {
    Ok(Size {
        width: size
            .width
            .checked_add(size.width % 2)
            .context(EvenSnafu)?,
        height: size
            .height
            .checked_add(size.height % 2)
            .context(EvenSnafu)?,
    })
}
