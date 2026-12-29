#include "audio/capture/channels.hpp"

#include "audio/format.hpp"
#include "harness/check.hpp"

#include <algorithm>
#include <cmath>
#include <cstddef>

namespace {

using voice::audio::Channels;
using voice::audio::Samples;

constexpr std::size_t FRAMES = 4800;

float _wave(std::size_t frame, float pitch)
{
  return 0.3F * std::sin(static_cast<float>(frame) * pitch);
}

float _loudest(const Samples& samples)
{
  return std::ranges::max(samples, {},
                          [](float sample) { return std::abs(sample); });
}

void records_only_the_channel_the_driver_names()
{
  Channels channels({.channels = 4, .mic = 2});
  Samples interleaved(FRAMES * 4);
  for (std::size_t frame = 0; frame < FRAMES; ++frame) {
    interleaved[frame * 4] = _wave(frame, 0.05F);
    interleaved[(frame * 4) + 1] = _wave(frame, 0.05F);
  }
  check(_loudest(channels.mono(interleaved)) == 0);
}

void finds_the_voice_next_to_louder_music()
{
  Channels channels({.channels = 4, .mic = {}});
  Samples interleaved(FRAMES * 4);
  for (std::size_t frame = 0; frame < FRAMES; ++frame) {
    interleaved[frame * 4] = 2 * _wave(frame, 0.05F);
    interleaved[(frame * 4) + 1] = 2 * _wave(frame, 0.05F);
    interleaved[(frame * 4) + 2] = _wave(frame, 0.11F);
  }
  const auto mono = channels.mono(interleaved);
  check(std::abs(mono.at(100) - _wave(100, 0.11F)) < 0.001F);
}

void keeps_full_volume_when_one_side_is_silent()
{
  Channels channels({.channels = 2, .mic = {}});
  Samples interleaved(FRAMES * 2);
  for (std::size_t frame = 0; frame < FRAMES; ++frame) {
    interleaved[frame * 2] = _wave(frame, 0.05F);
  }
  check(std::abs(_loudest(channels.mono(interleaved)) - 0.3F) < 0.001F);
}

}

int main()
{
  records_only_the_channel_the_driver_names();
  finds_the_voice_next_to_louder_music();
  keeps_full_volume_when_one_side_is_silent();
}
