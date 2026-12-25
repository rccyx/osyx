#include "model/model.hpp"

#include "model/command.hpp"
#include "model/snapshot.hpp"

#include <chrono>
#include <cstddef>
#include <functional>
#include <variant>

namespace clock_app {
namespace {
class Apply final
{
private:
  std::reference_wrapper<State> _state;
  Milliseconds _now;

public:
  Apply(State& state, Milliseconds now)
      : _state(state)
      , _now(now)
  {
  }

  void operator()(Mode mode) const
  {
    _state.get().select_mode(mode);
  }
  void operator()(Unit unit) const
  {
    _state.get().select_unit(unit);
  }
  void operator()(CycleMode cycle) const
  {
    _state.get().cycle_mode(cycle.direction);
  }
  void operator()(CycleUnit cycle) const
  {
    _state.get().cycle_unit(cycle.direction);
  }
  void operator()(Digit digit) const
  {
    _state.get().digit(digit.value, _now);
  }
  void operator()(Preset preset) const
  {
    _state.get().preset(preset.seconds);
  }
  void operator()(SelectLap select) const
  {
    _state.get().select_lap(select.offset);
  }
  void operator()(ScrollLaps scroll) const
  {
    _state.get().scroll_laps(scroll.direction);
  }

  void operator()(StepUnit step) const
  {
    if (step.unit) {
      _state.get().select_unit(*step.unit);
    }
    _state.get().step_unit(step.direction);
  }

  void operator()(Control control) const
  {
    switch (control) {
      case Control::toggle:
        _state.get().toggle(_now);
        break;
      case Control::reset:
        _state.get().reset();
        break;
      case Control::record_lap:
        _state.get().record_lap(_now);
        break;
      case Control::delete_lap:
        _state.get().delete_lap();
        break;
    }
  }
};
}

void State::apply(const Command& command, Milliseconds now)
{
  std::visit(Apply(*this, now), command);
}

Milliseconds Duration::total() const
{
  return std::chrono::hours(hours) + std::chrono::minutes(minutes) +
         std::chrono::seconds(seconds);
}

Snapshot State::snapshot(Milliseconds now) const
{
  Snapshot view;
  view.mode = _mode;
  _timer.project(view, now);
  _stopwatch.project(view, now);
  return view;
}

void State::restore(const Snapshot& view, Milliseconds now)
{
  _mode = view.mode;
  _timer.restore(view, now);
  _stopwatch.restore(view, now);
}

void State::select_mode(Mode mode)
{
  _mode = mode;
  _timer.end_digit_entry();
}

void State::cycle_mode(int direction)
{
  select_mode(
      static_cast<Mode>((static_cast<int>(_mode) + direction % 3 + 3) % 3));
}

void State::toggle(Milliseconds now)
{
  if (_mode == Mode::timer) {
    _timer.toggle(now);
  }
  else if (_mode == Mode::stopwatch) {
    _stopwatch.toggle(now);
  }
}

void State::reset()
{
  if (_mode == Mode::timer) {
    _timer.reset();
  }
  else if (_mode == Mode::stopwatch) {
    _stopwatch.clear();
  }
}

void State::clear_timer()
{
  _timer.clear();
}

void State::clear_stopwatch()
{
  _stopwatch.clear();
}

void State::select_unit(Unit unit)
{
  _timer.select_unit(unit);
}

void State::cycle_unit(int direction)
{
  _timer.cycle_unit(direction);
}

void State::step_unit(int direction)
{
  _timer.step_unit(direction);
}

void State::digit(int digit, Milliseconds now)
{
  _timer.digit(digit, now);
}

void State::preset(int seconds)
{
  _timer.preset(seconds);
}

bool State::start_timer(Milliseconds now)
{
  return _timer.start(now);
}

void State::record_lap(Milliseconds now)
{
  _stopwatch.record_lap(now);
}

void State::delete_lap()
{
  _stopwatch.delete_lap();
}

void State::select_lap(std::size_t offset)
{
  _stopwatch.select_lap(offset);
}

void State::scroll_laps(int direction)
{
  _stopwatch.scroll_laps(direction);
}

bool State::tick(Milliseconds now)
{
  return _timer.tick(now);
}

}
