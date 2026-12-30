#include "wave/strip.hpp"

#include "audio/format.hpp"
#include "wave/bars.hpp"
#include "wave/mesh.hpp"

#include <algorithm>
#include <cmath>
#include <vector>

namespace voice {

namespace {

constexpr double STEP = 5.93;
constexpr double THICK = 3.3;

double _ramp(double pixels, double over)
{
  return std::clamp((pixels / over) + 0.5, 0.0, 1.0);
}

}

std::vector<Bar> Strip::bars() const
{
  const auto count = std::floor(width() / STEP);
  const auto levels_each = _shown() * audio::BARS / count;
  const auto first = static_cast<int>(
      std::max(0.0, std::floor(_from * audio::BARS / levels_each)));
  std::vector<Bar> drawn;
  for (int at = first; at <= first + count + 1; ++at) {
    const auto level = at * levels_each;
    const auto x = _x(level / audio::BARS) + (THICK / 2);
    if (level >= static_cast<double>(levels().size()) || x > width()) {
      break;
    }
    _add(drawn,
         {.x = x,
          .loudness = loudest(levels(), {.from = level, .count = levels_each})});
  }
  return drawn;
}

void Strip::_add(std::vector<Bar>& drawn, const Spot& spot) const
{
  constexpr double TALL = 0.79;
  constexpr double SHRINK = 0.55;
  constexpr double SOFT = 4;
  constexpr double EDGE = 8;
  const auto inside =
      _ramp(spot.x - _x(_start), SOFT) * _ramp(_x(_end) - spot.x, SOFT);
  const auto lit = std::lerp(inside, 1 - inside, _flip);
  const auto shrunk = 1 - (SHRINK * inside * _flip);
  const auto visible = std::clamp((spot.x + EDGE) / EDGE, 0.0, 1.0);
  Bar bar{.x = spot.x,
          .y = height() / 2,
          .height =
              std::max(THICK, (0.02 + spot.loudness) * height() * TALL * shrunk),
          .width = THICK,
          .color = faded(muted(), 0.3 * (1 - lit) * visible)};
  drawn.push_back(bar);
  bar.color = faded(accent(), lit * visible);
  drawn.push_back(bar);
}

double Strip::_shown() const
{
  return std::max(0.01, _to - _from);
}

double Strip::_x(double seconds) const
{
  return (seconds - _from) / _shown() * width();
}

}
