#include "editor/selection.hpp"

#include "audio/parts.hpp"

#include <algorithm>

namespace voice {
namespace {

constexpr double SHORTEST = 0.6;
constexpr double SMALLEST_CUT = 0.05;
constexpr double SMALLEST_SIDE = 0.01;

double _closest_edges(double length)
{
  constexpr double APART = 0.3;
  return std::min(APART, length / 4);
}

}

Selection::Selection(double length)
    : _length(length)
    , _start(length * 0.2)
    , _end(length * 0.8)
{
}

double Selection::start() const
{
  return _start;
}

double Selection::end() const
{
  return _end;
}

double Selection::at(Edge edge) const
{
  return edge == Edge::start ? _start : _end;
}

bool Selection::cutting() const
{
  return _cutting;
}

bool Selection::can_keep() const
{
  return _length >= SHORTEST;
}

bool Selection::can_cut() const
{
  return can_keep() && _end - _start < _length - SMALLEST_CUT;
}

audio::Parts Selection::parts() const
{
  if (!_cutting) {
    return {
        {.start = _start, .end = _end}
    };
  }
  audio::Parts sides;
  if (_start > SMALLEST_SIDE) {
    sides.push_back({.start = 0, .end = _start});
  }
  if (_end < _length - SMALLEST_SIDE) {
    sides.push_back({.start = _end, .end = _length});
  }
  if (sides.empty()) {
    sides.push_back({.start = _length, .end = _length});
  }
  return sides;
}

void Selection::set_cutting(bool cutting)
{
  _cutting = cutting;
}

void Selection::move(Edge edge, double seconds)
{
  const auto apart = _closest_edges(_length);
  if (edge == Edge::start) {
    _start = std::clamp(seconds, 0.0, _end - apart);
  }
  else {
    _end = std::clamp(seconds, _start + apart, _length);
  }
}

}
