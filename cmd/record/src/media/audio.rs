use super::{
    _drain, Output, Packets,
    error::{
        AacFrameSnafu, BlockSnafu, CodecSnafu, EncoderSnafu, Error,
        RateSnafu, SendSnafu, StreamSnafu,
    },
};
use ::audio::capture::{CHANNELS, RATE};
use ffmpeg_next as ff;
use snafu::{OptionExt, ResultExt, ensure};

pub struct Audio {
    _encoder: ff::encoder::Audio,
    _index: usize,
    _pts: i64,
}

const CODEC: &str = "aac";
const TIME_BASE: ff::Rational = ff::Rational(1, 48_000);
const SAMPLES: usize = 1024;
// one AAC frame of SAMPLES at the 48 kHz time base
const STEP: i64 = 1024;
const FORMAT: ff::format::Sample =
    ff::format::Sample::F32(ff::format::sample::Type::Planar);

impl Audio {
    pub fn open(output: &mut Output) -> Result<Self, Error> {
        let codec = ff::encoder::find_by_name(CODEC)
            .context(CodecSnafu { codec: CODEC })?;
        let mut context =
            ff::codec::context::Context::new_with_codec(codec)
                .encoder()
                .audio()
                .context(EncoderSnafu { codec: CODEC })?;
        context.set_format(FORMAT);
        context.set_rate(i32::try_from(RATE).context(RateSnafu)?);
        context.set_channel_layout(ff::ChannelLayout::STEREO);
        context.set_bit_rate(256_000);
        context.set_time_base(TIME_BASE);
        if output
            .format()
            .flags()
            .contains(ff::format::Flags::GLOBAL_HEADER)
        {
            context.set_flags(ff::codec::Flags::GLOBAL_HEADER);
        }
        let encoder = context
            .open_as(codec)
            .context(EncoderSnafu { codec: CODEC })?;
        let size = encoder.frame_size();
        ensure!(
            usize::try_from(size) == Ok(SAMPLES),
            AacFrameSnafu { size }
        );
        let mut stream = output
            .add_stream(codec)
            .context(StreamSnafu { codec: CODEC })?;
        stream.set_parameters(&encoder);
        stream.set_time_base(TIME_BASE);
        Ok(Self {
            _encoder: encoder,
            _index: stream.index(),
            _pts: 0,
        })
    }

    pub fn encode(&mut self, samples: &[i16]) -> Result<(), Error> {
        ensure!(
            samples.len() == SAMPLES.saturating_mul(CHANNELS),
            BlockSnafu { len: samples.len() }
        );
        let mut frame = ff::frame::Audio::new(
            FORMAT,
            SAMPLES,
            ff::ChannelLayout::STEREO,
        );
        frame.set_rate(RATE);
        for channel in 0..CHANNELS {
            _fill(
                frame.plane_mut::<f32>(channel),
                samples.iter().skip(channel).step_by(CHANNELS),
            );
        }
        frame.set_pts(Some(self._pts));
        self._pts = self._pts.saturating_add(STEP);
        self._encoder.send_frame(&frame).context(SendSnafu)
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
}

fn _fill<'a>(
    plane: &mut [f32],
    samples: impl Iterator<Item = &'a i16>,
) {
    for (target, sample) in plane.iter_mut().zip(samples) {
        *target = f32::from(*sample) / 32768.0;
    }
}
