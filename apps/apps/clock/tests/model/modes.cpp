#include "harness/check.hpp"
#include "model/model.hpp"
#include "model/snapshot.hpp"

#include <chrono>

namespace {
using namespace std::chrono_literals;
using clock_app::Mode;
using clock_app::State;

void opens_on_the_clock()
{
  const State state;
  check(state.snapshot(0ms).mode == Mode::clock);
}

void cycling_wraps_in_both_directions()
{
  State state;
  state.cycle_mode(-1);
  check(state.snapshot(0ms).mode == Mode::stopwatch);
  state.cycle_mode(1);
  check(state.snapshot(0ms).mode == Mode::clock);
}

void stopwatch_keeps_running_in_another_mode()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.select_mode(Mode::clock);
  const auto view = state.snapshot(18'500ms);
  check(view.stopwatch_running && view.elapsed == 18'500ms);
}
}

int main()
{
  opens_on_the_clock();
  cycling_wraps_in_both_directions();
  stopwatch_keeps_running_in_another_mode();
}
