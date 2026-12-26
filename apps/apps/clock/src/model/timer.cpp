#include "model/timer.hpp"

#include "model/snapshot.hpp"

#include <algorithm>
#include <chrono>

namespace clock_app {
namespace {

using namespace std::chrono_literals;

[[nodiscard]] int _wrap(int value, int count)
{
  return ((value % count) + count) % count;
}

[[nodiscard]] int _maximum(Unit unit)
{
  return unit == Unit::hours ? 23 : 59;
}

[[nodiscard]] int& _field(Duration& duration, Unit unit)
{
  switch (unit) {
    case Unit::hours:
      return duration.hours;
    case Unit::minutes:
      return duration.minutes;
    case Unit::seconds:
      return duration.seconds;
  }
  return duration.minutes;
}

}

void Timer::project(Snapshot& view, Milliseconds now) const
{
  view.timer_phase = _timer_phase;
  view.duration = _duration;
  view.unit = _unit;
  view.timer_initial =
      _timer_phase == TimerPhase::ready ? _duration.total() : _initial;
  view.remaining = _remaining;
  if (_timer_phase == TimerPhase::ready) {
    view.remaining = view.timer_initial;
  }
  else if (_timer_phase == TimerPhase::running) {
    view.remaining = std::max(0ms, _deadline - now);
  }
}

void Timer::restore(const Snapshot& view, Milliseconds now)
{
  _timer_phase = view.timer_phase;
  _duration = view.duration;
  _unit = view.unit;
  _initial = view.timer_initial;
  _remaining = view.remaining;
  _deadline = now + _remaining;
  _digit_count = 0;
}

void Timer::reset()
{
  _duration = {.hours = 0, .minutes = 0, .seconds = 0};
  clear();
}

void Timer::end_digit_entry()
{
  _digit_count = 0;
}

void Timer::clear()
{
  _timer_phase = TimerPhase::ready;
  _initial = _duration.total();
  _remaining = _initial;
  _deadline = 0ms;
  _digit_count = 0;
}

void Timer::select_unit(Unit unit)
{
  if (_timer_phase != TimerPhase::ready) {
    return;
  }
  _unit = unit;
  _digit_count = 0;
}

void Timer::cycle_unit(int direction)
{
  select_unit(
      static_cast<Unit>(_wrap(static_cast<int>(_unit) + (direction % 3), 3)));
}

void Timer::step_unit(int direction)
{
  if (_timer_phase != TimerPhase::ready) {
    return;
  }
  auto& field = _field(_duration, _unit);
  const auto count = _maximum(_unit) + 1;
  field = _wrap(field + (direction % count), count);
  _digit_count = 0;
}

void Timer::digit(int digit, Milliseconds now)
{
  if (_timer_phase != TimerPhase::ready || digit < 0 || digit > 9) {
    return;
  }
  if (_digit_count == 2 || now < _digit_at || now - _digit_at > 900ms) {
    _digit_count = 0;
  }

  int candidate = digit;
  if (_digit_count == 1) {
    candidate += _digit_buffer * 10;
  }
  if (candidate > _maximum(_unit)) {
    candidate = digit;
    _digit_count = 0;
  }

  _field(_duration, _unit) = candidate;
  _digit_buffer = candidate;
  ++_digit_count;
  _digit_at = now;
}

void Timer::preset(int seconds)
{
  if (_timer_phase != TimerPhase::ready) {
    return;
  }
  seconds = std::clamp(seconds, 0, 86399);
  _duration = {
      .hours = seconds / 3600,
      .minutes = seconds / 60 % 60,
      .seconds = seconds % 60,
  };
  _digit_count = 0;
}

bool Timer::start(Milliseconds now)
{
  if (_timer_phase != TimerPhase::ready && _timer_phase != TimerPhase::finished) {
    return false;
  }
  const auto duration = _duration.total();
  if (duration <= 0ms) {
    return false;
  }
  _initial = duration;
  _remaining = duration;
  _deadline = now + duration;
  _timer_phase = TimerPhase::running;
  _digit_count = 0;
  return true;
}

bool Timer::tick(Milliseconds now)
{
  if (_timer_phase != TimerPhase::running || now < _deadline) {
    return false;
  }
  _remaining = 0ms;
  _timer_phase = TimerPhase::finished;
  return true;
}

void Timer::toggle(Milliseconds now)
{
  switch (_timer_phase) {
    case TimerPhase::ready:
    case TimerPhase::finished:
      (void)start(now);
      break;
    case TimerPhase::running:
      if (_deadline > now) {
        _remaining = _deadline - now;
        _timer_phase = TimerPhase::paused;
      }
      break;
    case TimerPhase::paused:
      _deadline = now + _remaining;
      _timer_phase = TimerPhase::running;
      break;
  }
}

}
