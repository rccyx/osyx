#ifndef CLOCK_MODEL_MODEL_HPP
#define CLOCK_MODEL_MODEL_HPP

#include "model/command.hpp"
#include "model/stopwatch.hpp"
#include "model/timer.hpp"

namespace clock_app {
class State final
{
private:
  Mode _mode{Mode::clock};
  Timer _timer;
  Stopwatch _stopwatch;

public:
  [[nodiscard]] Snapshot snapshot(Milliseconds now) const;
  void apply(const Command& command, Milliseconds now);
  void restore(const Snapshot& view, Milliseconds now);
  void clear_timer();
  void clear_stopwatch();
  void select_mode(Mode mode);
  void cycle_mode(int direction);
  void select_unit(Unit unit);
  void cycle_unit(int direction);
  void step_unit(int direction);
  void digit(int digit, Milliseconds now);
  void preset(int seconds);
  [[nodiscard]] bool start_timer(Milliseconds now);
  void toggle(Milliseconds now);
  void reset();
  void record_lap(Milliseconds now);
  void delete_lap();
  void select_lap(std::size_t offset);
  void scroll_laps(int direction);
  [[nodiscard]] bool tick(Milliseconds now);
};
}
#endif
