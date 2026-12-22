#include "harness/check.hpp"
#include "model/command.hpp"
#include "model/model.hpp"
#include "model/snapshot.hpp"
#include "terminal/terminal.hpp"
#include "ui/scene.hpp"
#include "ui/ui.hpp"

#include <chrono>
#include <optional>
#include <variant>

namespace {
using namespace clock_app;
using namespace std::chrono_literals;

template <class T> const T* _as(const std::optional<Command>& command)
{
  return command ? std::get_if<T>(&*command) : nullptr;
}

Snapshot _picker()
{
  State state;
  state.select_mode(Mode::timer);
  return state.snapshot(0ms);
}

void navigation_opens_the_clicked_mode()
{
  Renderer renderer;
  const State state;
  check(!render(renderer, state.snapshot(0ms)).empty());
  const auto timer = renderer.click(465, 472);
  const auto stopwatch = renderer.click(629, 472);
  check(_as<Mode>(timer) != nullptr && *_as<Mode>(timer) == Mode::timer);
  check(_as<Mode>(stopwatch) != nullptr &&
        *_as<Mode>(stopwatch) == Mode::stopwatch);
}

void middle_of_a_wheel_selects_its_unit()
{
  Renderer renderer;
  check(!render(renderer, _picker()).empty());
  const auto command = renderer.click(465, 220);
  check(_as<Unit>(command) != nullptr && *_as<Unit>(command) == Unit::minutes);
}

void neighbors_of_a_wheel_step_its_unit()
{
  Renderer renderer;
  check(!render(renderer, _picker()).empty());
  const auto above = renderer.click(465, 150);
  const auto below = renderer.click(465, 280);
  check(_as<StepUnit>(above) != nullptr && _as<StepUnit>(above)->direction == -1);
  check(_as<StepUnit>(below) != nullptr && _as<StepUnit>(below)->direction == 1);
}

void scrolling_steps_the_wheel_under_the_pointer()
{
  Renderer renderer;
  check(!render(renderer, _picker()).empty());
  const auto command =
      renderer.scroll({.kind = EventKind::scroll, .value = 1, .x = 303, .y = 220});
  const auto* step = _as<StepUnit>(command);
  check(step != nullptr && step->direction == 1 && step->unit == Unit::hours);
}

void preset_label_sets_its_duration()
{
  Renderer renderer;
  check(!render(renderer, _picker()).empty());
  const auto quarter = renderer.click(394, 335);
  const auto pomodoro = renderer.click(465, 335);
  check(_as<Preset>(quarter) != nullptr && _as<Preset>(quarter)->seconds == 900);
  check(_as<Preset>(pomodoro) != nullptr &&
        _as<Preset>(pomodoro)->seconds == 1500);
}

void scrolling_the_lap_table_moves_the_selection()
{
  Renderer renderer;
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(1s);
  state.record_lap(2s);
  state.record_lap(3s);
  check(!render(renderer, state.snapshot(4s)).empty());
  const auto command =
      renderer.scroll({.kind = EventKind::scroll, .value = 1, .x = 465, .y = 345});
  check(_as<ScrollLaps>(command) != nullptr &&
        _as<ScrollLaps>(command)->direction == 1);
}

void empty_space_does_nothing()
{
  Renderer renderer;
  check(!render(renderer, _picker()).empty());
  check(!renderer.click(5, 5) && !renderer.click(900, 439));
}
}

int main()
{
  navigation_opens_the_clicked_mode();
  middle_of_a_wheel_selects_its_unit();
  neighbors_of_a_wheel_step_its_unit();
  scrolling_steps_the_wheel_under_the_pointer();
  preset_label_sets_its_duration();
  scrolling_the_lap_table_moves_the_selection();
  empty_space_does_nothing();
}
