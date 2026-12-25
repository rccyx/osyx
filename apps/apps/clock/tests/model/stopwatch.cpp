#include "harness/check.hpp"
#include "model/model.hpp"
#include "model/snapshot.hpp"

#include <chrono>

namespace {
using namespace std::chrono_literals;
using clock_app::Lap;
using clock_app::Mode;
using clock_app::State;

void paused_time_does_not_count()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.toggle(4s);
  state.toggle(10s);
  check(state.snapshot(13s).elapsed == 7s);
}

void lap_while_stopped_is_ignored()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.record_lap(0ms);
  check(state.snapshot(0ms).laps.empty());
}

void split_leaves_out_the_pause_between_laps()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(2100ms);
  state.toggle(4s);
  state.toggle(10s);
  state.record_lap(12'300ms);
  const auto laps = state.snapshot(13s).laps;
  check(laps.size() == 2);
  check(laps[0] == Lap{.split = 2100ms, .total = 2100ms});
  check(laps[1] == Lap{.split = 4200ms, .total = 6300ms});
}

void deleting_a_lap_adds_its_split_to_the_next_one()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(1s);
  state.record_lap(3s);
  state.record_lap(6s);
  state.select_lap(1);
  state.delete_lap();
  const auto laps = state.snapshot(6s).laps;
  check(laps.size() == 2);
  check(laps[1] == Lap{.split = 5s, .total = 6s});
}

void deleting_a_lap_keeps_the_elapsed_time()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(1s);
  state.delete_lap();
  check(state.snapshot(5s).elapsed == 5s);
}

void lap_selection_stops_at_both_ends()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(1s);
  state.record_lap(2s);
  state.record_lap(3s);
  state.scroll_laps(10);
  check(state.snapshot(3s).lap_scroll == 2);
  state.scroll_laps(-10);
  check(state.snapshot(3s).lap_scroll == 0);
}

void new_lap_selects_itself()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(1s);
  state.record_lap(2s);
  state.scroll_laps(1);
  state.record_lap(3s);
  check(state.snapshot(3s).lap_scroll == 0);
}

void reset_clears_time_and_laps()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(1s);
  state.reset();
  const auto view = state.snapshot(5s);
  check(!view.stopwatch_running && view.elapsed == 0ms && view.laps.empty());
}

void snapshots_share_the_laps_instead_of_copying()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(1s);
  check(state.snapshot(1s).laps.data() == state.snapshot(2s).laps.data());
}

void revision_changes_only_with_the_laps()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(1s);
  const auto before = state.snapshot(1s).lap_revision;
  check(state.snapshot(2s).lap_revision == before);
  state.record_lap(3s);
  check(state.snapshot(3s).lap_revision != before);
}
}

int main()
{
  paused_time_does_not_count();
  lap_while_stopped_is_ignored();
  split_leaves_out_the_pause_between_laps();
  deleting_a_lap_adds_its_split_to_the_next_one();
  deleting_a_lap_keeps_the_elapsed_time();
  lap_selection_stops_at_both_ends();
  new_lap_selects_itself();
  reset_clears_time_and_laps();
  snapshots_share_the_laps_instead_of_copying();
  revision_changes_only_with_the_laps();
}
