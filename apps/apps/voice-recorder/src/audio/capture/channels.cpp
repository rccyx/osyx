#include "audio/capture/channels.hpp"

#include "audio/format.hpp"

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <span>
#include <vector>

namespace voice::audio {

Channels::Channels(const Layout& layout)
    : _layout(layout)
    , _energy(layout.channels)
    , _shared((layout.channels + 1) / 2)
    , _picked(layout.mic)
{
}

Samples Channels::mono(std::span<const float> interleaved)
{
  const auto channels = _layout.channels;
  if (channels == 1) {
    return {interleaved.begin(), interleaved.end()};
  }
  _measure(interleaved);
  _pick();
  const auto targets = _targets();
  if (_gains.empty()) {
    _gains = targets;
  }
  const auto frames = interleaved.size() / channels;
  Samples mixed(frames);
  for (std::size_t frame = 0; frame < frames; ++frame) {
    const auto turn = static_cast<float>(frame) / static_cast<float>(frames);
    for (std::size_t channel = 0; channel < channels; ++channel) {
      const auto gain = std::lerp(_gains[channel], targets[channel], turn);
      mixed[frame] += gain * interleaved[(frame * channels) + channel];
    }
  }
  _gains = targets;
  return mixed;
}

void Channels::_measure(std::span<const float> interleaved)
{
  const auto channels = _layout.channels;
  const auto frames = interleaved.size() / channels;
  const auto fade = std::exp2(-static_cast<double>(frames) / RATE);
  for (auto& energy : _energy) {
    energy *= fade;
  }
  for (auto& shared : _shared) {
    shared *= fade;
  }
  for (std::size_t at = 0; at < frames * channels; ++at) {
    const auto channel = at % channels;
    const auto sample = static_cast<double>(interleaved[at]);
    _energy[channel] += sample * sample;
    if (channel % 2 == 1) {
      _shared[channel / 2] += sample * static_cast<double>(interleaved[at - 1]);
    }
  }
}

double Channels::_score(std::size_t channel) const
{
  const auto partner = channel ^ 1U;
  const auto energy = _energy[channel];
  if (partner >= _layout.channels || energy <= 0 || _energy[partner] <= 0) {
    return energy;
  }
  const auto other = _energy[partner];
  const auto likeness = std::abs(_shared[channel / 2]) / std::sqrt(energy * other);
  const auto balance = std::min(energy, other) / std::max(energy, other);
  return energy * std::max(0.0, 1 - likeness) * (1 - balance);
}

void Channels::_pick()
{
  if (_layout.mic || _layout.channels == 2) {
    return;
  }
  constexpr double CLEARLY = 4;
  for (std::size_t channel = 0; channel < _layout.channels; ++channel) {
    if (!_picked || _score(channel) > CLEARLY * _score(*_picked)) {
      _picked = channel;
    }
  }
}

std::vector<float> Channels::_targets() const
{
  std::vector<float> gains(_layout.channels);
  if (_picked) {
    gains[*_picked] = 1;
    return gains;
  }
  constexpr double QUIETER = 16;
  const bool left = _energy[0] * QUIETER >= _energy[1];
  const bool right = _energy[1] * QUIETER >= _energy[0];
  const auto each = left && right ? 0.5F : 1.0F;
  gains[0] = left ? each : 0.0F;
  gains[1] = right ? each : 0.0F;
  return gains;
}

}
