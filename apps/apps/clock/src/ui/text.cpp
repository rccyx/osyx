#include "ui/text.hpp"

#include "model/snapshot.hpp"
#include "ui/canvas.hpp"

#include <algorithm>
#include <array>
#include <chrono>
#include <ctime>
#include <string>

namespace clock_app::ui {
std::string padded(long long n)
{
  return n >= 0 && n < 10 ? "0" + std::to_string(n) : std::to_string(n);
}

std::string duration_text(Milliseconds time, bool round_up)
{
  time = std::max(time, Milliseconds::zero());
  const auto count =
      round_up ? std::chrono::ceil<std::chrono::seconds>(time).count()
               : std::chrono::duration_cast<std::chrono::seconds>(time).count();
  const auto hours = count / 3600;
  const auto minutes = (count / 60) % 60;
  const auto seconds = count % 60;
  return (hours > 0 ? padded(hours) + ":" : "") + padded(minutes) + ":" +
         padded(seconds);
}

std::string centiseconds(Milliseconds time)
{
  return "." + padded((std::max(time, Milliseconds::zero()).count() / 10) % 100);
}

std::string wall_text(std::time_t wall_time, const char* format)
{
  std::tm local{};
  std::array<char, 128> buffer{};
  if (::localtime_r(&wall_time, &local) == nullptr) {
    return {};
  }
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wformat-nonliteral"
  const auto length = std::strftime(buffer.data(), buffer.size(), format, &local);
#pragma GCC diagnostic pop
  return {buffer.data(), length};
}

TextStyle digits(const DigitStyle& style)
{
  return {.size = style.size,
          .color = style.color,
          .opacity = style.opacity,
          .face = Face::digits,
          .spacing = style.spacing,
          .weight = 350};
}
}
