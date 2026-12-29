#include "audio/parts.hpp"

#include <algorithm>
#include <cmath>

namespace voice::audio {

double Part::seconds() const
{
  return end - start;
}

double Part::nearest(double second) const
{
  return std::clamp(second, start, end);
}

double nearest(const Parts& parts, double second)
{
  auto closest = parts.front().nearest(second);
  for (const auto& part : parts) {
    const auto candidate = part.nearest(second);
    if (std::abs(candidate - second) <= std::abs(closest - second)) {
      closest = candidate;
    }
  }
  return closest;
}

Parts remaining(const Parts& parts, double from)
{
  Parts left;
  for (const auto& part : parts) {
    if (part.end > from) {
      left.push_back({.start = std::max(part.start, from), .end = part.end});
    }
  }
  if (left.empty()) {
    left.push_back({.start = parts.back().end, .end = parts.back().end});
  }
  return left;
}

double second_after(const Parts& parts, double played)
{
  for (const auto& part : parts) {
    if (played < part.seconds()) {
      return part.start + played;
    }
    played -= part.seconds();
  }
  return parts.back().end;
}

}
