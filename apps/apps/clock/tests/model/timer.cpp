#include "harness/check.hpp"
#include "model/model.hpp"
#include "model/snapshot.hpp"

#include <chrono>

namespace {
using namespace std::chrono_literals;
using clock_app::Mode;
using clock_app::State;
using clock_app::TimerPhase;

void zero_duration_does_not_start()
{
  State state;
  state.preset(0);
  check(!state.start_timer(0ms));
  check(state.snapshot(0ms).timer_phase == TimerPhase::ready);
}

void running_timer_cannot_be_started_again()
{
  State state;
  state.preset(5);
  check(state.start_timer(0ms));
  check(!state.start_timer(2s));
  check(state.snapshot(2s).remaining == 3s);
}

void paused_time_does_not_count()
{
  State state;
  state.select_mode(Mode::timer);
  state.preset(25);
  check(state.start_timer(100s));
  state.toggle(105s);
  check(state.snapshot(200s).remaining == 20s);
  state.toggle(300s);
  check(state.snapshot(310s).remaining == 10s);
}

void paused_timer_never_completes()
{
  State state;
  state.select_mode(Mode::timer);
  state.preset(25);
  check(state.start_timer(0ms));
  state.toggle(5s);
  check(!state.tick(1h));
}

void completes_exactly_at_the_deadline()
{
  State state;
  state.preset(20);
  check(state.start_timer(0ms));
  check(!state.tick(19'999ms));
  check(state.tick(20s));
  check(state.snapshot(20s).timer_phase == TimerPhase::finished);
}

void late_completion_is_reported_once()
{
  State state;
  state.preset(2);
  check(state.start_timer(0ms));
  check(state.tick(1h));
  check(!state.tick(2h));
}

void keeps_running_while_another_mode_is_open()
{
  State state;
  state.select_mode(Mode::timer);
  state.preset(10);
  check(state.start_timer(0ms));
  state.select_mode(Mode::clock);
  check(state.snapshot(4s).remaining == 6s);
}

void finished_timer_repeats_its_duration()
{
  State state;
  state.select_mode(Mode::timer);
  state.preset(60);
  check(state.start_timer(0ms));
  check(state.tick(60s));
  state.toggle(90s);
  const auto view = state.snapshot(100s);
  check(view.timer_phase == TimerPhase::running && view.remaining == 50s);
}

void reset_clears_the_duration()
{
  State state;
  state.select_mode(Mode::timer);
  state.preset(60);
  check(state.start_timer(0ms));
  state.reset();
  const auto view = state.snapshot(1s);
  check(view.timer_phase == TimerPhase::ready && view.duration.total() == 0ms);
}
}

int main()
{
  zero_duration_does_not_start();
  running_timer_cannot_be_started_again();
  paused_time_does_not_count();
  paused_timer_never_completes();
  completes_exactly_at_the_deadline();
  late_completion_is_reported_once();
  keeps_running_while_another_mode_is_open();
  finished_timer_repeats_its_duration();
  reset_clears_the_duration();
}
