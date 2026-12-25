#include "harness/check.hpp"
#include "model/model.hpp"
#include "model/snapshot.hpp"
#include "ui/scene.hpp"
#include "ui/ui.hpp"

#include <chrono>

namespace {
using namespace clock_app;
using namespace std::chrono_literals;

void small_window_still_draws_the_laps()
{
  Renderer renderer;
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(1s);
  const auto placements = renderer.render({
      .size = {.width = 300, .height = 180, .cols = 30, .rows = 10},
      .theme = {},
      .state = state.snapshot(4s),
      .wall_time = WALL_TIME
  });
  check(placements.has_value() && !placements->empty());
}

void window_without_a_size_is_an_error()
{
  Renderer renderer;
  const State state;
  check(!renderer.render({.size = {},
                          .theme = {},
                          .state = state.snapshot(0ms),
                          .wall_time = WALL_TIME}));
}
}

int main()
{
  small_window_still_draws_the_laps();
  window_without_a_size_is_an_error();
}
