#include "ui/drawing.hpp"
#include "ui/text.hpp"

#include <algorithm>
#include <string>
#include <utility>

namespace clock_app::ui {
namespace {

[[nodiscard]] std::string _uppercase(std::string value)
{
  std::transform(value.begin(), value.end(), value.begin(), [](char ch) {
    return ch >= 'a' && ch <= 'z' ? static_cast<char>(ch - 'a' + 'A') : ch;
  });
  return value;
}

}

void draw_clock(const Drawing& drawing, std::time_t time)
{
  const auto& frame = drawing.frame;
  const auto heading = _uppercase(wall_text(time, "%A"));
  const auto hours = wall_text(time, "%H:%M");
  const auto seconds = wall_text(time, "%S");
  auto date = _uppercase(wall_text(time, "%e %B %Y"));
  if (!date.empty() && date.front() == ' ') {
    date.erase(0, 1);
  }
  draw_face(drawing, {.heading = heading,
                      .main = hours,
                      .minor = seconds,
                      .detail = date,
                      .region = frame.body,
                      .digit_size = 108.0 * frame.scale});
}

}
