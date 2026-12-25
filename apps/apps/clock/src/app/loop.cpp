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
#include <vector>

namespace clock_app {
namespace {
using namespace std::chrono_literals;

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

  [[nodiscard]] ryx::Result<void, std::error_code> run()
  {
    if (auto sized = _resize(); !sized) {
      return sized;
    }
    for (;;) {
      const auto frame = _wait_for_events();
      if (!frame) {
        return ryx::err(frame.error());
      }
      const auto active = _handle_events(*frame);
      if (!active) {
        return ryx::err(active.error());
      }
      if (!*active) {
        return ryx::ok();
      }
    }
  }

private:
  [[nodiscard]] ryx::Result<void, std::error_code> _resize()
  {
    const auto size = _terminal.get().size();
    if (!size) {
      return ryx::err(size.error());
    }
    _size = *size;
    _dirty = true;
    return ryx::ok();
  }

  [[nodiscard]] ryx::Result<void, std::error_code> _maintain(const Stamp& now)
  {
    const auto maintenance = _session.get().maintain(now);
    if (!maintenance) {
      return ryx::err(maintenance.error());
    }
    _dirty = _dirty || maintenance->modified;
    if (maintenance->completed) {
      notify_complete();
    }
    return ryx::ok();
  }

  [[nodiscard]] ryx::Result<void, std::error_code> _redraw(Milliseconds now)
  {
    if (_size.width > 0 && _size.height > 0) {
      auto placements = _renderer.render({.size = _size,
                                          .theme = _themes.current(),
                                          .state = _session.get().snapshot(now),
                                          .wall_time = std::time(nullptr)});
      if (!placements) {
        return ryx::err(placements.error());
      }
      if (auto shown = _terminal.get().present(_size, *placements); !shown) {
        return shown;
      }
    }
    _dirty = false;
    const auto after = clock_stamp();
    if (!after) {
      return ryx::err(after.error());
    }
    const auto delay = _display_delay(_session.get().snapshot(after->boot));
    _frame_due = delay == Milliseconds::max() ? delay : after->boot + delay;
    return ryx::ok();
  }

  [[nodiscard]] ryx::Result<void, std::error_code> _event(const Event& event)
  {
    if (event.kind == EventKind::resize) {
      return _resize();
    }
    const auto now = clock_stamp();
    if (!now) {
      return ryx::err(now.error());
    }
    if (auto maintained = _maintain(*now); !maintained) {
      return maintained;
    }
    const auto command = _input.command(_session.get().snapshot(now->boot), event);
    if (!command) {
      return ryx::ok();
    }
    _dirty = true;
    return _session.get().apply(*now, *command);
  }

  [[nodiscard]] ryx::Result<void, std::error_code> _refresh(const Stamp& now)
  {
    if (auto maintained = _maintain(now); !maintained) {
      return maintained;
    }
    if (now.boot >= _theme_due) {
      _dirty = _themes.refresh() || _dirty;
      _theme_due = now.boot + 1000ms;
    }
    if (_dirty || now.boot >= _frame_due) {
      return _redraw(now.boot);
    }
    return ryx::ok();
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
