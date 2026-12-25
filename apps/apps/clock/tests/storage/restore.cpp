#include "harness/check.hpp"
#include "model/command.hpp"
#include "model/snapshot.hpp"
#include "storage/database.hpp"
#include "storage/scenario.hpp"

#include <chrono>

namespace {
using namespace clock_app;
using namespace std::chrono_literals;

void running_timer_counts_the_time_it_was_closed()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::timer});
  apply(*session, {.at = 0ms, .command = Preset{.seconds = 600}});
  apply(*session, {.at = 0ms, .command = Control::toggle});

  const auto restored = db.load(after(30s));
  check(restored.has_value());
  check(restored->snapshot(after(30s).boot).remaining == 570s);
}

void paused_timer_waits_while_closed()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::timer});
  apply(*session, {.at = 0ms, .command = Preset{.seconds = 60}});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  apply(*session, {.at = 10s, .command = Control::toggle});

  const auto restored = db.load(after(1h));
  check(restored.has_value());
  const auto view = restored->snapshot(after(1h).boot);
  check(view.timer_phase == TimerPhase::paused && view.remaining == 50s);
}

void stopped_stopwatch_keeps_its_time_and_laps()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::stopwatch});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  apply(*session, {.at = 3s, .command = Control::record_lap});
  apply(*session, {.at = 8s, .command = Control::toggle});

  const auto restored = db.load(after(30s));
  check(restored.has_value());
  const auto view = restored->snapshot(after(30s).boot);
  check(!view.stopwatch_running && view.elapsed == 8s);
  check(view.laps.size() == 1 && view.laps[0].total == 3s);
}

void deleted_lap_stays_deleted()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::stopwatch});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  apply(*session, {.at = 1s, .command = Control::record_lap});
  apply(*session, {.at = 3s, .command = Control::record_lap});
  apply(*session, {.at = 6s, .command = Control::record_lap});
  apply(*session, {.at = 6s, .command = SelectLap{.offset = 1}});
  apply(*session, {.at = 6s, .command = Control::delete_lap});

  const auto restored = db.load(after(7s));
  check(restored.has_value());
  const auto laps = restored->snapshot(after(7s).boot).laps;
  check(laps.size() == 2);
  check(laps[1] == Lap{.split = 5s, .total = 6s});
}

void timer_keeps_counting_across_a_reboot()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::timer});
  apply(*session, {.at = 0ms, .command = Preset{.seconds = 600}});
  apply(*session, {.at = 0ms, .command = Control::toggle});

  const auto now = after_reboot(4min);
  const auto restored = db.load(now);
  check(restored.has_value());
  check(restored->snapshot(now.boot).remaining == 6min);
}

void session_expires_when_the_wall_clock_went_back_over_a_reboot()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::stopwatch});
  apply(*session, {.at = 0ms, .command = Control::toggle});

  const auto now = after_reboot(-1h);
  auto restored = db.load(now);
  check(restored.has_value());
  check(restored->maintain(now).has_value());
  check(restored->snapshot(now.boot).elapsed == 0ms);
}

void failed_open_can_be_retried()
{
  const Scratch scratch;
  Database db;
  check(!db.open(scratch.path() / "missing" / "clock.db"));
  check(db.open(scratch.database()).has_value());
  check(db.load(after(0ms)).has_value());
}
}

int main()
{
  running_timer_counts_the_time_it_was_closed();
  paused_timer_waits_while_closed();
  stopped_stopwatch_keeps_its_time_and_laps();
  deleted_lap_stays_deleted();
  timer_keeps_counting_across_a_reboot();
  session_expires_when_the_wall_clock_went_back_over_a_reboot();
  failed_open_can_be_retried();
}
