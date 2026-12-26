#ifndef CLOCK_UI_CANVAS_HPP
#define CLOCK_UI_CANVAS_HPP

#include "terminal/terminal.hpp"
#include "theme/theme.hpp"

#include <cairo.h>
#include <cstdint>
#include <memory>
#include <pango/pangocairo.h>
#include <ryx/result.hpp>
#include <span>
#include <string_view>
#include <system_error>

namespace clock_app::ui {

enum class Align : std::uint8_t
{
  left,
  center,
  right
};
enum class Face : std::uint8_t
{
  labels,
  digits
};

struct TextStyle
{
  double size{};
  Color color;
  double opacity{1.0};
  Face face{Face::labels};
  double spacing{};
  int weight{400};
};

struct Point
{
  double x{};
  double y{};
};

struct TextPlacement
{
  double x{};
  double baseline{};
  TextStyle style;
  Align align{Align::left};
};

struct Stroke
{
  Point from;
  Point to;
  double thickness{};
  Color color;
  double opacity{1.0};
};

struct TextFit
{
  TextStyle style;
  double width{};
};

struct Metrics
{
  double width{};
  double height{};
  double baseline{};
};

struct Rect
{
  // NOLINTNEXTLINE(misc-non-private-member-variables-in-classes)
  double x{}, y{}, width{}, height{};
  [[nodiscard]] bool contains(int px, int py) const;
};

class Canvas final
{
private:
  struct Impl;
  std::unique_ptr<Impl> _impl;

  [[nodiscard]] PangoLayout* _layout(std::string_view text,
                                     const TextStyle& style) const;

public:
  Canvas();
  ~Canvas();
  Canvas(const Canvas&) = delete;
  Canvas& operator=(const Canvas&) = delete;
  Canvas(Canvas&&) = delete;
  Canvas& operator=(Canvas&&) = delete;

  void begin();
  [[nodiscard]] Metrics measure(std::string_view text,
                                const TextStyle& style) const;
  void text(std::string_view text, const TextPlacement& placement);
  void line(const Stroke& stroke);
  [[nodiscard]] TextStyle fit(std::string_view text, TextFit fit) const;
  [[nodiscard]] ryx::Result<std::span<const Placement>, std::error_code>
  finish() const;
};

}

#endif
