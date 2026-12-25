#ifndef CLOCK_UI_DRAWING_HPP
#define CLOCK_UI_DRAWING_HPP

#include "ui/canvas.hpp"
#include "ui/ui.hpp"

#include <functional>
#include <optional>
#include <string_view>
#include <vector>

namespace clock_app::ui {

struct Frame
{
  double width{};
  double height{};
  double scale{};
  Rect body{};
  double nav_baseline{};
};

struct LapList
{
};
using ScrollTarget = std::variant<Unit, LapList>;

struct Hit
{
  Rect region;
  std::optional<Command> click = std::nullopt;
  std::optional<ScrollTarget> scroll = std::nullopt;
};

struct Drawing
{
  std::reference_wrapper<Canvas> canvas;
  Frame frame;
  Theme theme;
  Snapshot state;
  std::reference_wrapper<std::vector<Hit>> hits;
};

struct FaceLayout
{
  std::string_view heading;
  std::string_view main;
  std::string_view minor;
  std::string_view detail;
  Rect region;
  double digit_size{};
  std::optional<double> progress = std::nullopt;
};

[[nodiscard]] Frame make_frame(Size size);
void draw_face(const Drawing& drawing, const FaceLayout& face);
void draw_clock(const Drawing& drawing, std::time_t time);
void draw_timer(const Drawing& drawing, std::time_t time);
void draw_stopwatch(const Drawing& drawing);

}

#endif
