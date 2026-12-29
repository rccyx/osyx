#include "audio/playback/stretch.hpp"

#include "audio/format.hpp"
#include "harness/check.hpp"

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <span>

namespace {

using voice::audio::RATE;
using voice::audio::Samples;
using voice::audio::Stretch;

struct Heard
{
  std::size_t samples{};
  int crossings{};
};

Heard _play(double speed)
{
  std::size_t given = 0;
  const auto tone = [&given](std::span<float> samples) {
    const auto left = static_cast<std::size_t>(2 * RATE) - given;
    const auto count = std::min(samples.size(), left);
    for (auto& sample : samples.first(count)) {
      sample = std::sin(static_cast<float>(given++) * 0.0288F);
    }
    return count;
  };
  Stretch stretch(tone, {.speed = speed, .rate = RATE});
  Heard heard;
  Samples samples(1000);
  float last = 0;
  while (const auto count = stretch.read(samples)) {
    for (const auto sample : std::span(samples).first(count)) {
      heard.crossings += last < 0 && sample >= 0 ? 1 : 0;
      last = sample;
    }
    heard.samples += count;
  }
  return heard;
}

void plays_twice_as_fast_at_the_same_pitch()
{
  const auto normal = _play(1);
  const auto fast = _play(2);
  check(normal.samples == static_cast<std::size_t>(2 * RATE));
  check(std::abs(static_cast<double>(fast.samples) - RATE) < RATE * 0.03);
  check(std::abs(fast.crossings - (normal.crossings / 2)) < 10);
}

}

int main()
{
  plays_twice_as_fast_at_the_same_pitch();
}
