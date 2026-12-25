#ifndef CLOCK_UI_TEXT_HPP
#define CLOCK_UI_TEXT_HPP

#include "model/model.hpp"
#include "ui/canvas.hpp"

#include <ctime>
#include <string>

namespace clock_app::ui {
struct DigitStyle
{
  double size{};
  Color color;
  double opacity{1.0};
  double spacing{-0.065};
};

[[nodiscard]] std::string padded(long long n);
[[nodiscard]] std::string duration_text(Milliseconds time, bool round_up = false);
[[nodiscard]] std::string centiseconds(Milliseconds time);
[[nodiscard]] std::string wall_text(std::time_t wall_time, const char* format);
[[nodiscard]] TextStyle digits(const DigitStyle& style);
}

#endif
