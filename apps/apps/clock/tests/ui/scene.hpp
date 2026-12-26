#ifndef CLOCK_TESTS_UI_SCENE_HPP
#define CLOCK_TESTS_UI_SCENE_HPP

#include "harness/check.hpp"
#include "model/model.hpp"
#include "terminal/terminal.hpp"
#include "ui/ui.hpp"

#include <ctime>
#include <span>

inline constexpr clock_app::Size WINDOW{.width = 930,
                                        .height = 500,
                                        .cols = 100,
                                        .rows = 25};
inline constexpr std::time_t WALL_TIME = 1'796'677'422;

[[nodiscard]] inline std::span<const clock_app::Placement>
render(clock_app::Renderer& renderer, const clock_app::Snapshot& state)
{
  const auto placements = renderer.render(
      {.size = WINDOW, .theme = {}, .state = state, .wall_time = WALL_TIME});
  check(placements.has_value());
  return *placements;
}

#endif
