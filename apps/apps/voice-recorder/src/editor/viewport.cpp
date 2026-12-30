#include "editor/viewport.hpp"

#include <algorithm>

namespace voice {

Viewport::Viewport(double length)
    : _length(std::max(0.01, length))
    , _to(_length)
{
}

double Viewport::from() const
{
  return _from;
}

double Viewport::to() const
{
  return _to;
}

double Viewport::length() const
{
  return _length;
}

double Viewport::span() const
{
  return _to - _from;
}

double Viewport::seconds(double fraction) const
{
  return _from + (std::clamp(fraction, 0.0, 1.0) * span());
}

double Viewport::fraction(double seconds) const
{
  return (seconds - _from) / span();
}

void Viewport::pan(double seconds)
{
  const auto span = this->span();
  _from = std::clamp(_from + seconds, 0.0, _length - span);
  _to = _from + span;
}

void Viewport::zoom(const Zoom& zoom)
{
  constexpr double CLOSEST = 0.25;
  const auto still = seconds(zoom.fraction);
  const auto before = span();
  const auto after =
      std::clamp(before * zoom.factor, std::min(CLOSEST, _length), _length);
  _from =
      std::clamp(still - ((still - _from) * after / before), 0.0, _length - after);
  _to = _from + after;
}

void Viewport::reveal(double seconds)
{
  if (seconds < _from || seconds > _to) {
    pan(seconds - ((_from + _to) / 2));
  }
}

}
