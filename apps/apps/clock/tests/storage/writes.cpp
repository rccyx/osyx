#include "harness/check.hpp"
#include "model/command.hpp"
#include "model/snapshot.hpp"
#include "storage/database.hpp"
#include "storage/scenario.hpp"

#include <chrono>

namespace {
using namespace clock_app;
using namespace std::chrono_literals;

void changing_mode_leaves_the_stopwatch_alone()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::stopwatch});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  execute(scratch.database(), R"sql(
    CREATE TRIGGER guard BEFORE UPDATE ON stopwatch
    BEGIN SELECT RAISE(ABORT, 'changing mode wrote the stopwatch'); END;
  )sql");

  apply(*session, {.at = 1s, .command = Mode::clock});
  apply(*session, {.at = 2s, .command = Mode::stopwatch});
}

void pausing_leaves_the_laps_alone()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::stopwatch});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  apply(*session, {.at = 1s, .command = Control::record_lap});
  execute(scratch.database(), R"sql(
    CREATE TRIGGER guard_delete BEFORE DELETE ON laps
    BEGIN SELECT RAISE(ABORT, 'pausing deleted a lap'); END;
    CREATE TRIGGER guard_insert BEFORE INSERT ON laps
    BEGIN SELECT RAISE(ABORT, 'pausing rewrote a lap'); END;
  )sql");

  apply(*session, {.at = 4s, .command = Control::toggle});
}

void recording_a_lap_leaves_earlier_laps_alone()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::stopwatch});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  apply(*session, {.at = 2s, .command = Control::record_lap});
  execute(scratch.database(), R"sql(
    CREATE TRIGGER guard_delete BEFORE DELETE ON laps
    BEGIN SELECT RAISE(ABORT, 'recording deleted a lap'); END;
    CREATE TRIGGER guard_update BEFORE UPDATE ON laps
    BEGIN SELECT RAISE(ABORT, 'recording changed a lap'); END;
  )sql");

  apply(*session, {.at = 5s, .command = Control::record_lap});
}

void failed_reset_keeps_the_timer_running()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::timer});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  execute(scratch.database(), R"sql(
    CREATE TRIGGER guard BEFORE DELETE ON timer
    BEGIN SELECT RAISE(ABORT, 'the disk said no'); END;
  )sql");

  check(!session->apply(after(1s), Control::reset));
  check(session->snapshot(after(1s).boot).timer_phase == TimerPhase::running);
}

void failed_reset_leaves_the_saved_timer_untouched()
{
  const Scratch scratch;
  Database db;
  check(db.open(scratch.database()).has_value());
  auto session = db.load(after(0ms));
  check(session.has_value());
  apply(*session, {.at = 0ms, .command = Mode::timer});
  apply(*session, {.at = 0ms, .command = Control::toggle});
  execute(scratch.database(), R"sql(
    CREATE TRIGGER guard BEFORE DELETE ON timer
    BEGIN SELECT RAISE(ABORT, 'the disk said no'); END;
  )sql");
  check(!session->apply(after(1s), Control::reset));

  const auto restored = db.load(after(1s));
  check(restored.has_value());
  const auto view = restored->snapshot(after(1s).boot);
  check(view.timer_phase == TimerPhase::running);
  check(view.duration.total() == 25min);
}
}

int main()
{
  changing_mode_leaves_the_stopwatch_alone();
  pausing_leaves_the_laps_alone();
  recording_a_lap_leaves_earlier_laps_alone();
  failed_reset_keeps_the_timer_running();
  failed_reset_leaves_the_saved_timer_untouched();
}
