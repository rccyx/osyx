#ifndef CLOCK_MODEL_TIMER_HPP
#define CLOCK_MODEL_TIMER_HPP

#include "model/snapshot.hpp"

namespace clock_app {
class Timer final
{
private:
  TimerPhase _timer_phase{TimerPhase::ready};
  Duration _duration{};
  Unit _unit{Unit::minutes};
  Milliseconds _initial{};
  Milliseconds _remaining{};
  Milliseconds _deadline{};
  int _digit_buffer{};
  int _digit_count{};
  Milliseconds _digit_at{};

public:
  void project(Snapshot& view, Milliseconds now) const;
  void restore(const Snapshot& view, Milliseconds now);
  void clear();
  void reset();
  void end_digit_entry();
  void select_unit(Unit unit);
  void cycle_unit(int direction);
  void step_unit(int direction);
  void digit(int digit, Milliseconds now);
  void preset(int seconds);
  [[nodiscard]] bool start(Milliseconds now);
  void toggle(Milliseconds now);
  [[nodiscard]] bool tick(Milliseconds now);
};
}
#endif
