#ifndef CLOCK_MODEL_STOPWATCH_HPP
#define CLOCK_MODEL_STOPWATCH_HPP

#include "model/snapshot.hpp"

#include <vector>

namespace clock_app {
class Stopwatch final
{
private:
  bool _stopwatch_running{};
  Milliseconds _stopwatch_base{};
  Milliseconds _stopwatch_since{};
  std::vector<Lap> _laps;
  std::size_t _lap_scroll{};
  std::uint64_t _revision{};

public:
  Stopwatch() = default;
  void project(Snapshot& view, Milliseconds now) const;
  void restore(const Snapshot& view, Milliseconds now);
  void clear();
  void toggle(Milliseconds now);
  void record_lap(Milliseconds now);
  void delete_lap();
  void select_lap(std::size_t offset);
  void scroll_laps(int direction);
};
}
#endif
