#include "app/loop.hpp"

#include "app/input.hpp"
#include "app/notification.hpp"
#include "model/snapshot.hpp"
#include "storage/session.hpp"
#include "storage/stamp.hpp"
#include "terminal/terminal.hpp"
#include "theme/theme.hpp"
#include "ui/ui.hpp"

#include <algorithm>
#include <chrono>
#include <ctime>
#include <functional>
#include <ryx/result.hpp>
#include <span>
#include <system_error>
#include <utility>
#include <vector>

namespace clock_app {
namespace {
using namespace std::chrono_literals;
using Outcome = ryx::Result<void, std::error_code>;

Milliseconds _until_wall_second()
{
  const auto wall = std::chrono::duration_cast<Milliseconds>(
      std::chrono::system_clock::now().time_since_epoch());
  const auto remainder = (wall.count() % 1000 + 1000) % 1000;
  return Milliseconds{1000 - remainder};
}

Milliseconds _display_delay(const Snapshot& state)
{
  switch (state.mode) {
    case Mode::clock:
      return _until_wall_second();
    case Mode::timer:
      if (state.timer_phase == TimerPhase::running) {
        const auto remainder = state.remaining % 1000ms;
        return remainder == 0ms ? 1000ms : remainder;
      }
      break;
    case Mode::stopwatch:
      if (state.stopwatch_running) {
        return 33ms;
      }
      break;
  }
  return Milliseconds::max();
}

class Loop final
{
private:
  std::reference_wrapper<Terminal> _terminal;
  std::reference_wrapper<Session> _session;
  Renderer _renderer;
  Input _input{_renderer};
  ThemeWatcher _themes;
  Size _size{};
  bool _dirty{true};
  Milliseconds _theme_due{};
  Milliseconds _frame_due{};

public:
  Loop(Terminal& terminal, Session& session)
      : _terminal(terminal)
      , _session(session)
  {
  }

  [[nodiscard]] Outcome run()
  {
    auto active = _resize().transform([] { return true; });
    while (active && *active) {
      active =
          _wait_for_events().and_then([this](const std::vector<Event>& events) {
            return _handle_events(events);
          });
    }
    return std::move(active).transform([](bool) {});
  }

private:
  [[nodiscard]] Outcome _resize()
  {
    return _terminal.get().size().transform([this](const Size& size) {
      _size = size;
      _dirty = true;
    });
  }

  [[nodiscard]] Outcome _maintain(const Stamp& now)
  {
    return _session.get().maintain(now).transform(
        [this](const Maintenance& change) {
          _dirty = _dirty || change.modified;
          if (change.completed) {
            notify_complete();
          }
        });
  }

  [[nodiscard]] Outcome _present(Milliseconds now)
  {
    if (_size.width <= 0 || _size.height <= 0) {
      return ryx::ok();
    }
    return _renderer
        .render({.size = _size,
                 .theme = _themes.current(),
                 .state = _session.get().snapshot(now),
                 .wall_time = std::time(nullptr)})
        .and_then([this](std::span<const Placement> placements) {
          return _terminal.get().present(_size, placements);
        });
  }

  [[nodiscard]] Outcome _redraw(Milliseconds now)
  {
    return _present(now)
        .and_then(clock_stamp)
        .transform([this](const Stamp& after) {
          _dirty = false;
          const auto delay = _display_delay(_session.get().snapshot(after.boot));
          _frame_due = delay == Milliseconds::max() ? delay : after.boot + delay;
        });
  }

  [[nodiscard]] Outcome _apply(const Stamp& now, const Event& event)
  {
    const auto command = _input.command(_session.get().snapshot(now.boot), event);
    if (!command) {
      return ryx::ok();
    }
    _dirty = true;
    return _session.get().apply(now, *command);
  }

  [[nodiscard]] Outcome _event(const Event& event)
  {
    if (event.kind == EventKind::resize) {
      return _resize();
    }
    return clock_stamp().and_then([this, &event](const Stamp& now) {
      return _maintain(now).and_then(
          [this, &now, &event] { return _apply(now, event); });
    });
  }

  [[nodiscard]] Outcome _refresh(const Stamp& now)
  {
    return _maintain(now).and_then([this, &now]() -> Outcome {
      if (now.boot >= _theme_due) {
        _dirty = _themes.refresh() || _dirty;
        _theme_due = now.boot + 1000ms;
      }
      if (_dirty || now.boot >= _frame_due) {
        return _redraw(now.boot);
      }
      return ryx::ok();
    });
  }

  [[nodiscard]] ryx::Result<std::vector<Event>, std::error_code> _wait_for_events()
  {
    return clock_stamp()
        .and_then([this](const Stamp& now) { return _refresh(now); })
        .and_then(clock_stamp)
        .and_then([this](const Stamp& now) {
          const auto deadline = std::min(
              {_theme_due, _frame_due, _session.get().next_due(now.boot)});
          return _terminal.get().wait(std::max(0ms, deadline - now.boot));
        });
  }

  [[nodiscard]] ryx::Result<bool, std::error_code>
  _handle_events(std::span<const Event> events)
  {
    for (const auto& event : events) {
      if (event.kind == EventKind::quit) {
        return ryx::ok(false);
      }
      if (auto handled = _event(event); !handled) {
        return ryx::err(handled.error());
      }
    }
    return ryx::ok(true);
  }
};
}

ryx::Result<void, std::error_code> run_loop(Terminal& terminal, Session& session)
{
  Loop loop(terminal, session);
  return loop.run();
}
}
