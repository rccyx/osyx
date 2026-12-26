#include "ui/drawing.hpp"

#include "terminal/terminal.hpp"

#include <algorithm>

namespace clock_app::ui {
Frame make_frame(Size size)
{
  const auto width = static_cast<double>(size.width);
  const auto height = static_cast<double>(size.height);
  const auto scale = std::min({width / 680.0, height / 355.0, 2.5});
  const auto padding = 12.0 * scale;
  return {
      .width = width,
      .height = height,
      .scale = scale,
      .body = {.x = padding,
               .y = padding,
               .width = width - (2.0 * padding),
               .height = height - (78.0 * scale)},
      .nav_baseline = height - (18.0 * scale)
  };
}
}
