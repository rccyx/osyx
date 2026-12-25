#include "app/input.hpp"

#include "model/command.hpp"
#include "model/snapshot.hpp"
#include "terminal/terminal.hpp"
#include "ui/ui.hpp"

#include <optional>

namespace clock_app {
namespace {
std::optional<Command> _timer_key(const Snapshot& state, const Event& event)
{
  if (state.timer_phase != TimerPhase::ready) {
    return std::nullopt;
  }
  if (event.kind == EventKind::left || event.kind == EventKind::right) {
    return CycleUnit{.direction = event.kind == EventKind::left ? -1 : 1};
  }
  if (event.kind == EventKind::up || event.kind == EventKind::down) {
    return StepUnit{.direction = event.kind == EventKind::up ? -1 : 1};
  }
  if (event.kind == EventKind::digit) {
    return Digit{.value = event.value};
  }
  return std::nullopt;
}

std::optional<Command> _stopwatch_key(EventKind kind)
{
  if (kind == EventKind::up || kind == EventKind::down) {
    return ScrollLaps{.direction = kind == EventKind::down ? 1 : -1};
  }
  if (kind == EventKind::lap) {
    return Control::record_lap;
  }
  if (kind == EventKind::delete_lap) {
    return Control::delete_lap;
  }
  return std::nullopt;
}

std::optional<Command> _transport(const Snapshot& state, EventKind kind)
{
  if (kind == EventKind::enter || kind == EventKind::space) {
    return Control::toggle;
  }
  if (kind == EventKind::reset) {
    return Control::reset;
  }
  const bool running = state.mode == Mode::timer
                           ? state.timer_phase == TimerPhase::running
                           : state.stopwatch_running;
  if ((kind == EventKind::start && !running) ||
      (kind == EventKind::pause && running))
  {
    return Control::toggle;
  }
  return std::nullopt;
}

std::optional<Command> _keyboard(const Snapshot& state, const Event& event)
{
  if (state.mode == Mode::clock) {
    return std::nullopt;
  }
  if (const auto transport = _transport(state, event.kind)) {
    return transport;
  }
  return state.mode == Mode::timer ? _timer_key(state, event)
                                   : _stopwatch_key(event.kind);
}
}

Input::Input(const Renderer& renderer)
    : _renderer(renderer)
{
}

std::optional<Command> Input::command(const Snapshot& state,
                                      const Event& event) const
{
  if (event.kind == EventKind::tab || event.kind == EventKind::backtab) {
    return CycleMode{.direction = event.kind == EventKind::tab ? 1 : -1};
  }
  if (event.kind == EventKind::click) {
    return _renderer.get().click(event.x, event.y);
  }
  if (event.kind == EventKind::scroll) {
    return _renderer.get().scroll(event);
  }
  return _keyboard(state, event);
}
}
