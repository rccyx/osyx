#include "wave/thumb.hpp"

#include "wave/bars.hpp"
#include "wave/mesh.hpp"

#include <vector>

namespace voice {

std::vector<Bar> Thumb::bars() const
{
  constexpr int COUNT = 44;
  constexpr double THICK = 2.2;
  std::vector<Bar> drawn;
  const auto each = static_cast<double>(levels().size()) / COUNT;
  for (int at = 0; at < COUNT; ++at) {
    const auto level = loudest(levels(), {.from = at * each, .count = each});
    Bar bar{.x = (THICK / 2) + (at * (width() - THICK) / (COUNT - 1)),
            .y = height() / 2,
            .height = 3.4 + (level * (height() - 3.4)),
            .width = THICK,
            .color = faded(muted(), 0.4 * (1 - _lit))};
    drawn.push_back(bar);
    bar.color = faded(accent(), 0.95 * _lit);
    drawn.push_back(bar);
  }
  return drawn;
}

}
