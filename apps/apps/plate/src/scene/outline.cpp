#include "scene/outline.hpp"

#include <array>
#include <charconv>
#include <cstddef>
#include <optional>
#include <string_view>
#include <utility>
#include <vector>

namespace plate {
namespace {
constexpr int CURVE_STEPS = 5;

struct Point
{
  float x{}, y{};
};

class Path final
{
private:
  std::string_view _text;

public:
  explicit Path(std::string_view text)
      : _text(text)
  {
  }

  void skip_gaps()
  {
    const auto next = _text.find_first_not_of(" ,\n\t");
    _text.remove_prefix(next == std::string_view::npos ? _text.size() : next);
  }

  [[nodiscard]] std::optional<char> command()
  {
    skip_gaps();
    constexpr std::string_view known = "MLCZ";
    if (_text.empty() || !known.contains(_text.front())) {
      return std::nullopt;
    }
    const auto letter = _text.front();
    _text.remove_prefix(1);
    return letter;
  }

  [[nodiscard]] std::optional<float> number()
  {
    skip_gaps();
    float value = 0;
    const auto* const start = _text.data();
    const auto parsed = std::from_chars(start, start + _text.size(), value);
    if (parsed.ptr == start) {
      return std::nullopt;
    }
    _text.remove_prefix(static_cast<std::size_t>(parsed.ptr - start));
    return value;
  }

  [[nodiscard]] std::optional<Point> point()
  {
    const auto x = number();
    const auto y = x ? number() : std::nullopt;
    if (!y) {
      return std::nullopt;
    }
    return Point{.x = (*x / 50.0F) - 1.0F, .y = 1.0F - (*y / 50.0F)};
  }
};

class Tracer final
{
private:
  std::vector<Segment> _segments;
  Point _start;
  Point _at;

  void _line(Point to)
  {
    if (to.x != _at.x || to.y != _at.y) {
      _segments.push_back({_at.x, _at.y, to.x, to.y});
    }
    _at = to;
  }

  void _curve(const std::array<Point, 3>& points)
  {
    const auto from = _at;
    const auto& [first, second, to] = points;
    for (int step = 1; step <= CURVE_STEPS; ++step) {
      const auto t = static_cast<float>(step) / static_cast<float>(CURVE_STEPS);
      const auto s = 1.0F - t;
      const auto blend = [&](float a, float b, float c, float d) {
        return (s * s * s * a) + (3 * s * s * t * b) + (3 * s * t * t * c) +
               (t * t * t * d);
      };
      _line({.x = blend(from.x, first.x, second.x, to.x),
             .y = blend(from.y, first.y, second.y, to.y)});
    }
  }

public:
  [[nodiscard]] bool step(char command, Path& path)
  {
    if (command == 'Z') {
      _line(_start);
      return false;
    }
    const auto first = path.point();
    if (!first) {
      return false;
    }
    if (command == 'M') {
      _start = _at = *first;
      return true;
    }
    if (command == 'L') {
      _line(*first);
      return true;
    }
    const auto second = path.point();
    const auto last = path.point();
    if (second && last) {
      _curve({*first, *second, *last});
    }
    return last.has_value();
  }

  [[nodiscard]] std::vector<Segment> take()
  {
    return std::move(_segments);
  }
};
}

std::vector<Segment> trace_outline(std::string_view svg)
{
  constexpr std::string_view opening = " d=\"";
  const auto start = svg.find(opening);
  if (start == std::string_view::npos) {
    return {};
  }
  svg.remove_prefix(start + opening.size());
  Path path(svg.substr(0, svg.find('"')));
  Tracer tracer;
  while (const auto command = path.command()) {
    auto current = *command;
    while (tracer.step(current, path)) {
      current = current == 'M' ? 'L' : current;
    }
  }
  return tracer.take();
}
}
