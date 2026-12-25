#include "model/stopwatch.hpp"

#include "model/snapshot.hpp"

#include <algorithm>
#include <chrono>
#include <cstddef>
#include <cstdint>
#include <vector>

namespace clock_app {
using namespace std::chrono_literals;

void Stopwatch::project(Snapshot& view, Milliseconds now) const
{
  view.stopwatch_running = _stopwatch_running;
  view.elapsed = _stopwatch_base;
  if (_stopwatch_running) {
    view.elapsed += std::max(0ms, now - _stopwatch_since);
  }
  view.laps = _laps;
  view.lap_scroll = _lap_scroll;
  view.lap_revision = _revision;
}

void Stopwatch::restore(const Snapshot& view, Milliseconds now)
{
  _stopwatch_running = view.stopwatch_running;
  _stopwatch_base = view.elapsed;
  _stopwatch_since = now;
  _laps = std::vector<Lap>(view.laps.begin(), view.laps.end());
  _lap_scroll = 0;
  ++_revision;
}

void Stopwatch::clear()
{
  _stopwatch_running = false;
  _stopwatch_base = 0ms;
  _stopwatch_since = 0ms;
  if (!_laps.empty()) {
    ++_revision;
    _laps.clear();
  }
  _lap_scroll = 0;
}

void Stopwatch::record_lap(Milliseconds now)
{
  if (!_stopwatch_running || _laps.size() >= 10000U) {
    return;
  }
  const auto total = _stopwatch_base + std::max(0ms, now - _stopwatch_since);
  const auto previous = _laps.empty() ? 0ms : _laps.back().total;
  ++_revision;
  _laps.push_back({.split = std::max(0ms, total - previous), .total = total});
  _lap_scroll = 0;
}

void Stopwatch::delete_lap()
{
  if (_laps.empty()) {
    return;
  }
  const auto index = _laps.size() - 1 - _lap_scroll;
  ++_revision;
  _laps.erase(_laps.begin() + static_cast<std::ptrdiff_t>(index));
  if (index < _laps.size()) {
    const auto previous = index == 0 ? 0ms : _laps.at(index - 1).total;
    _laps.at(index).split = _laps.at(index).total - previous;
  }
  _lap_scroll = _laps.empty() ? 0 : std::min(_lap_scroll, _laps.size() - 1);
}

void Stopwatch::select_lap(std::size_t offset)
{
  if (!_laps.empty()) {
    _lap_scroll = std::min(offset, _laps.size() - 1);
  }
}

void Stopwatch::scroll_laps(int direction)
{
  if (_laps.empty()) {
    return;
  }
  if (direction > 0) {
    const auto steps = static_cast<std::size_t>(direction);
    const auto available = _laps.size() - 1 - _lap_scroll;
    _lap_scroll += std::min(available, steps);
  }
  else if (direction < 0) {
    const auto steps =
        static_cast<std::size_t>(-(static_cast<std::int64_t>(direction)));
    _lap_scroll -= std::min(_lap_scroll, steps);
  }
}

void Stopwatch::toggle(Milliseconds now)
{
  if (_stopwatch_running) {
    _stopwatch_base += std::max(0ms, now - _stopwatch_since);
    _stopwatch_running = false;
  }
  else {
    _stopwatch_since = now;
    _stopwatch_running = true;
  }
}

}
