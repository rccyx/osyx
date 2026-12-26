#include "harness/check.hpp"
#include "model/command.hpp"
#include "model/snapshot.hpp"
#include "storage/database.hpp"
#include "storage/scenario.hpp"

#include <chrono>
#include <filesystem>
#include <sqlite3.h>

namespace {
using namespace clock_app;
using namespace std::chrono_literals;

int _rows(const std::filesystem::path& file)
{
  sqlite3* db{};
  check(sqlite3_open_v2(file.c_str(), &db, SQLITE_OPEN_READONLY, nullptr) ==
        SQLITE_OK);
  sqlite3_stmt* count{};
  check(sqlite3_prepare_v2(db,
                           "SELECT (SELECT count(*) FROM timer)+(SELECT count(*) "
                           "FROM stopwatch)+(SELECT count(*) FROM laps)",
                           -1, &count, nullptr) == SQLITE_OK);
  check(sqlite3_step(count) == SQLITE_ROW);
  const auto rows = sqlite3_column_int(count, 0);
  check(sqlite3_finalize(count) == SQLITE_OK);
  check(sqlite3_close(db) == SQLITE_OK);
  return rows;
}

void timer_that_ended_while_closed_completes_once()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::timer});
  apply(*session, {.at = 0ms, .command = Preset{.seconds = 600}});
  apply(*session, {.at = 0ms, .command = Control::toggle});

  auto restored = db.load(after(11min));
  check(restored.has_value());
  const auto first = restored->maintain(after(11min));
  check(first.has_value() && first->completed);
  const auto second = restored->maintain(after(12min));
  check(second.has_value() && !second->completed);
}

void timer_expires_a_day_after_its_last_change()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::timer});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  apply(*session, {.at = 1min, .command = Control::toggle});

  check(session->maintain(after(24h)).has_value());
  check(session->snapshot(after(24h).boot).timer_phase == TimerPhase::paused);
  check(session->maintain(after(24h + 1min)).has_value());
  check(session->snapshot(after(24h + 1min).boot).timer_phase ==
        TimerPhase::ready);
}

void stopwatch_outlives_a_timer_that_was_changed_earlier()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::timer});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  apply(*session, {.at = 1min, .command = Mode::stopwatch});
  apply(*session, {.at = 1min, .command = Control::toggle});

  check(session->maintain(after(24h)).has_value());
  const auto view = session->snapshot(after(24h).boot);
  check(view.timer_phase == TimerPhase::ready && view.stopwatch_running);
}

void preferences_never_expire()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::timer});
  apply(*session, {.at = 0ms, .command = Preset{.seconds = 600}});

  const auto restored = db.load(after(720h));
  check(restored.has_value());
  const auto view = restored->snapshot(after(720h).boot);
  check(view.mode == Mode::timer && view.duration.total() == 10min);
}

void expired_activity_is_deleted_from_disk()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::stopwatch});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  apply(*session, {.at = 1s, .command = Control::record_lap});
  check(_rows(scratch.database()) == 2);

  check(session->maintain(after(25h)).has_value());
  check(_rows(scratch.database()) == 0);
}

void nothing_is_due_once_everything_expired()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::stopwatch});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  check(session->maintain(after(25h)).has_value());
  check(session->next_due(after(25h).boot) == Milliseconds::max());
}
}

int main()
{
  timer_that_ended_while_closed_completes_once();
  timer_expires_a_day_after_its_last_change();
  stopwatch_outlives_a_timer_that_was_changed_earlier();
  preferences_never_expire();
  expired_activity_is_deleted_from_disk();
  nothing_is_due_once_everything_expired();
}
