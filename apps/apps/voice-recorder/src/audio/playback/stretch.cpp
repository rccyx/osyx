#include "audio/playback/stretch.hpp"

#include "audio/format.hpp"

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <iterator>
#include <numbers>
#include <span>
#include <utility>

namespace voice::audio {
namespace {

constexpr std::size_t COARSE = 4;

float _rise(std::size_t at, std::size_t count)
{
  const auto turn = static_cast<float>(at) / static_cast<float>(count);
  return 0.5F - (0.5F * std::cos(std::numbers::pi_v<float> * turn));
}

}

Stretch::Stretch(Source source, const Pace& pace)
    : _source(std::move(source))
    , _speed(pace.speed)
    , _hop(static_cast<std::size_t>(pace.rate / 50))
    , _reach(static_cast<std::size_t>(pace.rate / 100))
{
}

std::size_t Stretch::read(std::span<float> samples)
{
  if (_speed == 1) {
    return _source(samples);
  }
  std::size_t written = 0;
  while (written < samples.size()) {
    if (_taken == _ready.size() && !_fill()) {
      break;
    }
    const auto count = std::min(samples.size() - written, _ready.size() - _taken);
    std::ranges::copy(std::span(_ready).subspan(_taken, count),
                      samples.subspan(written).begin());
    _taken += count;
    written += count;
  }
  return written;
}

bool Stretch::_fill()
{
  const auto needed = static_cast<std::size_t>(_position) + _reach + (2 * _hop);
  _input.resize(std::max(_input.size(), needed));
  while (_heard < needed && !_ended) {
    const auto count = _source(std::span(_input).subspan(_heard, needed - _heard));
    _heard += count;
    _ended = count == 0;
  }
  if (_heard <= static_cast<std::size_t>(_position)) {
    return false;
  }
  _step();
  return true;
}

void Stretch::_step()
{
  const auto around = static_cast<std::size_t>(_position);
  const auto start = _tail.empty() ? around : _match(around);
  _ready.resize(_hop);
  _taken = 0;
  for (std::size_t at = 0; at < _hop; ++at) {
    const auto rise = _rise(at, _hop);
    const auto old = _tail.empty() ? _input[start + at] : _tail[at];
    _ready[at] = std::lerp(old, _input[start + at], rise);
  }
  const auto next = std::span(_input).subspan(start + _hop, _hop);
  _tail.assign(next.begin(), next.end());
  _position += static_cast<double>(_hop) * _speed;
  const auto spent = static_cast<std::size_t>(_position);
  _drop(spent > _reach ? spent - _reach : 0);
}

std::size_t Stretch::_match(std::size_t around) const
{
  const auto first = around > _reach ? around - _reach : 0;
  auto best = around;
  auto score = _likeness(around);
  for (auto start = first; start <= around + _reach; start += COARSE) {
    const auto found = _likeness(start);
    if (found > score) {
      score = found;
      best = start;
    }
  }
  return best;
}

float Stretch::_likeness(std::size_t start) const
{
  float shared = 0;
  float energy = 1e-9F;
  for (std::size_t at = 0; at < _hop; at += COARSE) {
    const auto sample = _input[start + at];
    shared += sample * _tail[at];
    energy += sample * sample;
  }
  return shared / std::sqrt(energy);
}

void Stretch::_drop(std::size_t count)
{
  const auto gone = std::min(count, _input.size());
  _input.erase(_input.begin(), std::next(_input.begin(), std::ptrdiff_t(gone)));
  _heard -= std::min(gone, _heard);
  _position -= static_cast<double>(gone);
}

}
