#include "audio/meter.hpp"

#include "audio/format.hpp"

#include <QList>
#include <algorithm>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <span>

namespace voice::audio {
namespace {

float _loudness(double power)
{
  constexpr double SILENCE = 1e-12;
  constexpr double FLOOR = 56;
  constexpr double SPAN = 44;
  constexpr double CURVE = 1.35;
  const auto decibels = 10 * std::log10(power + SILENCE);
  const auto level = std::clamp((decibels + FLOOR) / SPAN, 0.0, 1.0);
  return static_cast<float>(std::pow(level, CURVE));
}

}

Meter::Meter(int rate)
    : _rate(rate)
    , _bar(std::max(1, rate / BARS))
{
}

void Meter::add(std::span<const float> samples)
{
  _samples += static_cast<std::int64_t>(samples.size());
  while (!samples.empty()) {
    if (_filled == _bar || _bars.isEmpty()) {
      _bars.push_back(0);
      _energy = 0;
      _filled = 0;
    }
    const auto room = static_cast<std::size_t>(_bar - _filled);
    const auto part = samples.first(std::min(room, samples.size()));
    for (const auto sample : part) {
      const auto wide = static_cast<double>(sample);
      _energy += wide * wide;
    }
    _filled += static_cast<int>(part.size());
    _bars.back() = _loudness(_energy / _filled);
    samples = samples.subspan(part.size());
  }
}

double Meter::seconds() const
{
  return static_cast<double>(_samples) / _rate;
}

const QList<float>& Meter::bars() const
{
  return _bars;
}

Waveform Meter::waveform() const
{
  return {.seconds = seconds(), .bars = _bars};
}

}
