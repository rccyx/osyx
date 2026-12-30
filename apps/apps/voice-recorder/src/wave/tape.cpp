#include "wave/tape.hpp"

#include "audio/format.hpp"
#include "wave/bars.hpp"
#include "wave/mesh.hpp"

#include <algorithm>
#include <cmath>
#include <vector>

namespace voice {
namespace {

constexpr double STEP = 6.4;
constexpr double THICK = 3.4;
constexpr double TALL = 0.79;
constexpr double GROWS_OVER = 3.4;

}

double Tape::seconds_in(double pixels) const
{
  return pixels / STEP / audio::BARS * _zoom;
}

double Tape::within_reach(double zoom) const
{
  constexpr double CLOSEST = 0.25;
  const auto shown = 2 * _reach();
  const auto widest = std::max(1.0, static_cast<double>(levels().size()) / shown);
  return std::clamp(zoom, CLOSEST * audio::BARS / shown, widest);
}

double Tape::_now() const
{
  return _seconds * audio::BARS / _zoom;
}

double Tape::_reach() const
{
  return std::max(1.0, width() / 2 / STEP);
}

std::vector<Bar> Tape::bars() const
{
  std::vector<Bar> drawn;
  _add_wave(drawn);
  if (_live) {
    _add_dots(drawn);
  }
  return drawn;
}

void Tape::_add_wave(std::vector<Bar>& drawn) const
{
  const auto now = _now();
  const auto last =
      ((_skipped + static_cast<double>(levels().size())) / _zoom) - 1;
  const auto end =
      _live ? std::min(last, std::floor(now)) : std::min(last, now + _reach());
  const auto first = static_cast<int>(std::max(0.0, std::floor(now - _reach())));
  for (int at = first; at <= end; ++at) {
    const auto away = std::abs(at - now) / _reach();
    if (away >= 1) {
      continue;
    }
    const auto young = 1 - std::clamp((now - at) / GROWS_OVER, 0.0, 1.0);
    const auto grown = _live ? 1 - std::pow(young, 3) : 1;
    const auto level =
        loudest(levels(), {.from = (at * _zoom) - _skipped, .count = _zoom});
    const auto fade = std::pow(1 - away, 0.55);
    const auto played = std::clamp(now - at + 0.5, 0.0, 1.0);
    Bar bar{.x = (width() / 2) + ((at - now) * STEP),
            .y = height() / 2,
            .height = std::max(THICK, (0.02 + level) * height() * TALL * grown),
            .width = THICK,
            .color = faded(muted(), 0.42 * fade * (1 - played))};
    if (played < 1) {
      drawn.push_back(bar);
    }
    if (played > 0) {
      bar.color = faded(accent(), fade * played * _strength);
      drawn.push_back(bar);
    }
  }
}

void Tape::_add_dots(std::vector<Bar>& drawn) const
{
  constexpr double DOT = 2.6;
  const auto now = _now();
  for (int at = static_cast<int>(std::ceil(now)) + 1; at < now + _reach(); ++at) {
    const auto away = (at - now) / _reach();
    drawn.push_back({.x = (width() / 2) + ((at - now) * STEP),
                     .y = height() / 2,
                     .height = DOT,
                     .width = DOT,
                     .color = faded(muted(), 0.34 * (1 - away))});
  }
}

}
