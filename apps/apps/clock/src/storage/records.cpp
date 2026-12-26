#include "storage/records.hpp"

#include "model/snapshot.hpp"
#include "storage/sql.hpp"
#include "storage/stamp.hpp"

#include <algorithm>
#include <array>
#include <chrono>
#include <cstddef>
#include <optional>
#include <ryx/result.hpp>
#include <span>
#include <sqlite3.h>
#include <system_error>
#include <utility>
#include <vector>

namespace clock_app::records {
namespace {
using namespace std::chrono_literals;
constexpr auto RETENTION = std::chrono::duration_cast<Milliseconds>(24h);

void _restore_preferences(const sql::Statement& row, Snapshot& snapshot)
{
  const auto seconds = static_cast<int>(row.number(1));
  snapshot.mode = static_cast<Mode>(row.number(0));
  snapshot.duration = {.hours = seconds / 3600,
                       .minutes = (seconds / 60) % 60,
                       .seconds = seconds % 60};
  snapshot.unit = static_cast<Unit>(row.number(2));
}

ryx::Result<void, std::error_code> _read_preferences(sqlite3* db,
                                                     Snapshot& snapshot)
{
  return sql::first_row(
             db,
             "SELECT mode, duration_seconds, unit FROM preferences WHERE id = 1")
      .and_then([&snapshot](const std::optional<sql::Statement>& row)
                    -> ryx::Result<void, std::error_code> {
        if (!row) {
          return ryx::err(std::make_error_code(std::errc::no_message));
        }
        _restore_preferences(*row, snapshot);
        return ryx::ok();
      });
}

void _restore_timer(const sql::Statement& row, Loaded& loaded)
{
  const auto& now = loaded.now.get();
  auto& snapshot = loaded.view;
  snapshot.timer_phase = static_cast<TimerPhase>(row.number(0));
  snapshot.timer_initial = Milliseconds{row.number(1)};
  snapshot.remaining = Milliseconds{row.number(2)};
  const auto elapsed = time_away({.boot = Milliseconds{row.number(3)},
                                  .wall = Milliseconds{row.number(4)},
                                  .boot_id = row.text(6)},
                                 now);
  loaded.timer_expiry =
      now.boot + std::max(0ms, Milliseconds{row.number(5)} - elapsed);
  if (snapshot.timer_phase == TimerPhase::running) {
    snapshot.remaining = std::max(0ms, snapshot.remaining - elapsed);
  }
}

ryx::Result<void, std::error_code> _read_timer(sqlite3* db, Loaded& loaded)
{
  return sql::first_row(db, R"sql(
    SELECT phase, duration_ms, remaining_ms, anchor_boot_ms, anchor_wall_ms,
           ttl_ms, boot_id
    FROM timer WHERE id = 1
  )sql")
      .transform([&loaded](const std::optional<sql::Statement>& row) {
        if (row) {
          _restore_timer(*row, loaded);
        }
      });
}

void _restore_stopwatch(const sql::Statement& row, Loaded& loaded)
{
  const auto& now = loaded.now.get();
  auto& snapshot = loaded.view;
  snapshot.stopwatch_running = row.number(0) != 0;
  snapshot.elapsed = Milliseconds{row.number(1)};
  const auto elapsed = time_away({.boot = Milliseconds{row.number(2)},
                                  .wall = Milliseconds{row.number(3)},
                                  .boot_id = row.text(5)},
                                 now);
  loaded.stopwatch_expiry =
      now.boot + std::max(0ms, Milliseconds{row.number(4)} - elapsed);
  if (snapshot.stopwatch_running) {
    snapshot.elapsed += std::min(elapsed, RETENTION);
  }
}

ryx::Result<void, std::error_code> _read_stopwatch(sqlite3* db, Loaded& loaded)
{
  return sql::first_row(db, R"sql(
    SELECT running, elapsed_ms, anchor_boot_ms, anchor_wall_ms, ttl_ms, boot_id
    FROM stopwatch WHERE id = 1
  )sql")
      .transform([&loaded](const std::optional<sql::Statement>& row) {
        if (row) {
          _restore_stopwatch(*row, loaded);
        }
      });
}

ryx::Result<void, std::error_code> _read_laps(sqlite3* db, std::vector<Lap>& rows)
{
  const auto laps = sql::Statement::prepare(
      db, "SELECT split_ms, total_ms FROM laps ORDER BY lap_no");
  if (!laps) {
    return ryx::err(laps.error());
  }
  for (;;) {
    const auto result = laps->next();
    if (!result) {
      return ryx::err(result.error());
    }
    if (!*result) {
      break;
    }
    rows.push_back({.split = Milliseconds{laps->number(0)},
                    .total = Milliseconds{laps->number(1)}});
  }
  return ryx::ok();
}

ryx::Result<void, std::error_code> _write_timer(sqlite3* db, const Saved& saved)
{
  const auto& snapshot = saved.view;
  const auto& now = saved.now.get();
  if (saved.timer_expiry == 0ms || snapshot.timer_phase == TimerPhase::ready) {
    return sql::exec(db, "DELETE FROM timer");
  }
  const std::array<sqlite3_int64, 6> values{
      static_cast<sqlite3_int64>(snapshot.timer_phase),
      snapshot.timer_initial.count(),
      snapshot.remaining.count(),
      now.boot.count(),
      now.wall.count(),
      std::clamp(saved.timer_expiry - now.boot, 0ms, RETENTION).count()};
  return sql::update(db, {.query = R"sql(
    INSERT OR REPLACE INTO timer
      (id, phase, duration_ms, remaining_ms, anchor_boot_ms, anchor_wall_ms,
       ttl_ms, boot_id)
    VALUES (1, ?, ?, ?, ?, ?, ?, ?)
  )sql",
                          .values = values,
                          .boot_id = now.boot_id});
}

ryx::Result<void, std::error_code> _write_stopwatch(sqlite3* db,
                                                    const Saved& saved)
{
  const auto& snapshot = saved.view;
  const auto& now = saved.now.get();
  if (saved.stopwatch_expiry == 0ms) {
    return sql::exec(db, "DELETE FROM stopwatch");
  }
  const std::array<sqlite3_int64, 5> values{
      snapshot.stopwatch_running ? 1 : 0, snapshot.elapsed.count(),
      now.boot.count(), now.wall.count(),
      std::clamp(saved.stopwatch_expiry - now.boot, 0ms, RETENTION).count()};
  return sql::update(db, {.query = R"sql(
    INSERT INTO stopwatch
      (id, running, elapsed_ms, anchor_boot_ms, anchor_wall_ms, ttl_ms, boot_id)
    VALUES (1, ?, ?, ?, ?, ?, ?)
    ON CONFLICT (id) DO UPDATE SET
      running = excluded.running,
      elapsed_ms = excluded.elapsed_ms,
      anchor_boot_ms = excluded.anchor_boot_ms,
      anchor_wall_ms = excluded.anchor_wall_ms,
      ttl_ms = excluded.ttl_ms,
      boot_id = excluded.boot_id
  )sql",
                          .values = values,
                          .boot_id = now.boot_id});
}

struct LapShift
{
  std::size_t first;
  std::span<const Lap> laps;
};

ryx::Result<void, std::error_code> _shift_laps(sqlite3* db, const LapShift& shift)
{
  if (shift.first >= shift.laps.size()) {
    return ryx::ok();
  }
  const auto update = sql::Statement::prepare(db, R"sql(
    UPDATE laps SET lap_no = ?, split_ms = ?
    WHERE stopwatch_id = 1 AND lap_no = ?
  )sql");
  if (!update) {
    return ryx::err(update.error());
  }

  auto number = static_cast<sqlite3_int64>(shift.first) + 1;
  for (const auto& lap : shift.laps.subspan(shift.first)) {
    const std::array values{number, static_cast<sqlite3_int64>(lap.split.count()),
                            static_cast<sqlite3_int64>(number + 1)};
    if (auto shifted = update->bind(values, std::nullopt).and_then([&update] {
          return update->execute();
        });
        !shifted)
    {
      return shifted;
    }
    ++number;
  }
  return ryx::ok();
}

ryx::Result<void, std::error_code> _write_laps(sqlite3* db, const Saved& saved)
{
  if (saved.appended_lap) {
    const auto& lap = saved.view.laps.back();
    const std::array values{static_cast<sqlite3_int64>(saved.view.laps.size()),
                            static_cast<sqlite3_int64>(lap.split.count()),
                            static_cast<sqlite3_int64>(lap.total.count())};
    return sql::update(
        db,
        {.query = "INSERT INTO laps (stopwatch_id, lap_no, split_ms, total_ms) "
                  "VALUES (1, ?, ?, ?)",
         .values = values,
         .boot_id = std::nullopt});
  }
  if (!saved.deleted_lap) {
    return ryx::ok();
  }
  const auto first = *saved.deleted_lap;
  const std::array values{static_cast<sqlite3_int64>(first + 1U)};
  return sql::update(
             db,
             {.query = "DELETE FROM laps WHERE stopwatch_id = 1 AND lap_no = ?",
              .values = values,
              .boot_id = std::nullopt})
      .and_then([&] {
        return _shift_laps(db, {.first = first, .laps = saved.view.laps});
      });
}

ryx::Result<void, std::error_code> _save_stopwatch(sqlite3* db, const Saved& saved)
{
  if (!saved.stopwatch) {
    return ryx::ok();
  }
  return _write_stopwatch(db, saved).and_then(
      [db, &saved]() -> ryx::Result<void, std::error_code> {
        if (saved.stopwatch_expiry == 0ms) {
          return ryx::ok();
        }
        return _write_laps(db, saved);
      });
}

ryx::Result<void, std::error_code> _write_preferences(sqlite3* db,
                                                      const Snapshot& view)
{
  const std::array<sqlite3_int64, 3> values{
      static_cast<sqlite3_int64>(view.mode),
      std::chrono::duration_cast<std::chrono::seconds>(view.duration.total())
          .count(),
      static_cast<sqlite3_int64>(view.unit)};
  return sql::update(db, {.query = R"sql(
    UPDATE preferences SET mode = ?, duration_seconds = ?, unit = ? WHERE id = 1
  )sql",
                          .values = values,
                          .boot_id = std::nullopt});
}
}

ryx::Result<Loaded, std::error_code> read(sqlite3* db, const Stamp& now)
{
  Loaded loaded{.view = {}, .laps = {}, .now = now};
  return _read_preferences(db, loaded.view)
      .and_then([&] { return _read_timer(db, loaded); })
      .and_then([&] { return _read_stopwatch(db, loaded); })
      .and_then([&] { return _read_laps(db, loaded.laps); })
      .transform([&] { return std::move(loaded); });
}

ryx::Result<void, std::error_code> write(sqlite3* db, const Saved& saved)
{
  sql::Transaction transaction(db);
  return transaction.begin()
      .and_then([&]() -> ryx::Result<void, std::error_code> {
        if (saved.preferences) {
          return _write_preferences(db, saved.view);
        }
        return ryx::ok();
      })
      .and_then([&]() -> ryx::Result<void, std::error_code> {
        if (saved.timer) {
          return _write_timer(db, saved);
        }
        return ryx::ok();
      })
      .and_then([&] { return _save_stopwatch(db, saved); })
      .and_then([&] { return transaction.commit(); });
}
}
