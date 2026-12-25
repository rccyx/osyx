#include "storage/session.hpp"

#include "model/command.hpp"
#include "model/snapshot.hpp"
#include "storage/database.hpp"
#include "storage/stamp.hpp"

#include <algorithm>
#include <chrono>
#include <cstddef>
#include <optional>
#include <ryx/result.hpp>
#include <system_error>
#include <utility>
#include <variant>

namespace clock_app {
namespace {
using namespace std::chrono_literals;
constexpr auto RETENTION = 24h;

bool _timer_changed(const Snapshot& before, const Snapshot& after)
{
  return before.timer_phase != after.timer_phase ||
         before.timer_initial != after.timer_initial ||
         before.remaining != after.remaining;
}

bool _has_stopwatch(const Snapshot& view)
{
  return view.stopwatch_running || view.elapsed != 0ms || !view.laps.empty();
}

std::optional<std::size_t> _deleted_lap(const Snapshot& before,
                                        const Snapshot& after)
{
  if (before.laps.size() == after.laps.size() + 1U) {
    return before.laps.size() - 1U - before.lap_scroll;
  }
  return std::nullopt;
}
}

Session::Session(const Database& database)
    : _database(database)
{
}

Snapshot Session::snapshot(Milliseconds now) const
{
  return _state.snapshot(now);
}

ryx::Result<void, std::error_code> Session::apply(const Stamp& now,
                                                  const Command& command)
{
  if (std::holds_alternative<SelectLap>(command) ||
      std::holds_alternative<ScrollLaps>(command))
  {
    _state.apply(command, now.boot);
    return ryx::ok();
  }
  const auto before = _state.snapshot(now.boot);
  auto pending = *this;
  pending._state.apply(command, now.boot);
  return pending._persist(pending._changes(before, now)).transform([&] {
    *this = std::move(pending);
  });
}

Session::Changes Session::_changes(const Snapshot& before, const Stamp& now)
{
  const auto after = _state.snapshot(now.boot);
  const bool timer = _timer_changed(before, after);
  const bool laps = before.lap_revision != after.lap_revision;
  const bool has_timer = before.timer_phase != TimerPhase::ready ||
                         after.timer_phase != TimerPhase::ready;
  const bool stopwatch = before.stopwatch_running != after.stopwatch_running ||
                         before.elapsed != after.elapsed || laps;
  if (timer) {
    _timer_expiry =
        after.timer_phase == TimerPhase::ready ? 0ms : now.boot + RETENTION;
  }
  if (stopwatch) {
    _stopwatch_expiry = _has_stopwatch(after) ? now.boot + RETENTION : 0ms;
  }
  return {.now = now,
          .preferences = before.mode != after.mode ||
                         before.duration != after.duration ||
                         before.unit != after.unit,
          .timer = timer && has_timer,
          .stopwatch = stopwatch,
          .appended_lap = after.laps.size() > before.laps.size(),
          .deleted_lap = _deleted_lap(before, after)};
}

ryx::Result<void, std::error_code> Session::_persist(const Changes& changes)
{
  if (!changes.preferences && !changes.timer && !changes.stopwatch) {
    return ryx::ok();
  }
  return _database.get()._save(*this, changes);
}

ryx::Result<Maintenance, std::error_code> Session::maintain(const Stamp& now)
{
  if (now.boot < next_due(now.boot)) {
    return ryx::ok(Maintenance{});
  }
  auto pending = *this;
  return pending._maintain(now).transform([&](Maintenance change) {
    *this = std::move(pending);
    return change;
  });
}

ryx::Result<Maintenance, std::error_code> Session::_maintain(const Stamp& now)
{
  Changes changes{.now = now, .deleted_lap = std::nullopt};
  if (_timer_expiry != 0ms && now.boot >= _timer_expiry) {
    _state.clear_timer();
    _timer_expiry = 0ms;
    changes.timer = true;
  }
  if (_stopwatch_expiry != 0ms && now.boot >= _stopwatch_expiry) {
    _state.clear_stopwatch();
    _stopwatch_expiry = 0ms;
    changes.stopwatch = true;
  }
  const bool completed = _state.tick(now.boot);
  changes.timer = changes.timer || completed;
  if (const auto saved = _persist(changes); !saved) {
    return ryx::err(saved.error());
  }
  return ryx::ok(Maintenance{.modified = changes.timer || changes.stopwatch,
                             .completed = completed});
}

Milliseconds Session::next_due(Milliseconds now) const
{
  auto deadline = _timer_expiry == 0ms ? Milliseconds::max() : _timer_expiry;
  const auto view = _state.snapshot(now);
  if (view.timer_phase == TimerPhase::running) {
    deadline = std::min(deadline, now + view.remaining);
  }
  if (_stopwatch_expiry != 0ms) {
    deadline = std::min(deadline, _stopwatch_expiry);
  }
  return deadline;
}
}
