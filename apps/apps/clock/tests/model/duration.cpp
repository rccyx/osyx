#include "harness/check.hpp"
#include "model/model.hpp"
#include "model/snapshot.hpp"

#include <chrono>

namespace {
using namespace std::chrono_literals;
using clock_app::Duration;
using clock_app::State;
using clock_app::Unit;

void starts_at_twenty_five_minutes()
{
  const State state;
  const auto view = state.snapshot(0ms);
  check(view.duration.total() == 25min && view.unit == Unit::minutes);
}

void stepping_past_either_end_wraps_only_that_unit()
{
  State state;
  state.select_unit(Unit::hours);
  state.step_unit(-1);
  check(state.snapshot(0ms).duration == Duration{.hours = 23, .minutes = 25});
  state.step_unit(1);
  check(state.snapshot(0ms).duration == Duration{.hours = 0, .minutes = 25});
}

void cycling_units_wraps_from_the_first_to_the_last()
{
  State state;
  state.select_unit(Unit::hours);
  state.cycle_unit(-1);
  check(state.snapshot(0ms).unit == Unit::seconds);
}

void second_digit_extends_the_first()
{
  State state;
  state.digit(4, 0ms);
  state.digit(5, 300ms);
  check(state.snapshot(300ms).duration.minutes == 45);
}

void third_digit_starts_over()
{
  State state;
  state.digit(4, 0ms);
  state.digit(5, 300ms);
  state.digit(1, 600ms);
  check(state.snapshot(600ms).duration.minutes == 1);
}

void digit_after_the_typing_pause_starts_over()
{
  State state;
  state.digit(1, 0ms);
  state.digit(3, 1000ms);
  check(state.snapshot(1000ms).duration.minutes == 3);
}

void digit_past_the_units_maximum_replaces_the_value()
{
  State state;
  state.select_unit(Unit::hours);
  state.digit(2, 0ms);
  state.digit(9, 100ms);
  check(state.snapshot(100ms).duration == Duration{.hours = 9, .minutes = 25});
}

void preset_stays_under_a_day()
{
  State state;
  state.preset(999'999);
  check(state.snapshot(0ms).duration.total() == 23h + 59min + 59s);
}

void running_timer_ignores_the_picker()
{
  State state;
  state.preset(5);
  check(state.start_timer(0ms));
  state.preset(60);
  state.digit(9, 1ms);
  state.step_unit(1);
  check(state.snapshot(1ms).duration.total() == 5s);
}
}

int main()
{
  starts_at_twenty_five_minutes();
  stepping_past_either_end_wraps_only_that_unit();
  cycling_units_wraps_from_the_first_to_the_last();
  second_digit_extends_the_first();
  third_digit_starts_over();
  digit_after_the_typing_pause_starts_over();
  digit_past_the_units_maximum_replaces_the_value();
  preset_stays_under_a_day();
  running_timer_ignores_the_picker();
}
