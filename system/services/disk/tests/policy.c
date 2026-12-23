#include "policy.h"

#include "check.h"

#include <string.h>

static const uint64_t GIB = UINT64_C(1) << 30;

static void measure_(struct disk_state* state, struct disk_reading reading)
{
  if (!reading.space.total)
    reading.space.total = 500 * GIB;
  disk_update(state, reading);
}

static uint64_t rounded_(uint64_t bytes)
{
  return (bytes + GIB / 2) / GIB;
}

static void scales_down_but_caps_large_disks_(void)
{
  const struct
  {
    uint64_t total, low, very_low, full;
  } disks[] = {{10, 0, 0, 1},    {20, 0, 0, 2},    {40, 6, 0, 2},
               {80, 12, 6, 2},   {200, 20, 10, 2}, {500, 20, 10, 2},
               {4000, 20, 10, 2}};
  for (size_t i = 0; i < sizeof(disks) / sizeof(*disks); i++) {
    const uint64_t total = disks[i].total * GIB;
    check(rounded_(disk_limit(LOW, total)) == disks[i].low);
    check(rounded_(disk_limit(VERY_LOW, total)) == disks[i].very_low);
    check(rounded_(disk_limit(FULL, total)) == disks[i].full);
  }
}

static void half_full_small_disk_stays_quiet_(void)
{
  struct disk_state state = {0};
  disk_update(&state, (struct disk_reading){{40 * GIB, 20 * GIB, 0, 0}, 1});
  check(disk_visible(&state) == CLEAR);
}

static void sudden_drop_reports_only_the_worst_level_(void)
{
  struct disk_state state = {0};
  measure_(&state, (struct disk_reading){{.available = 50 * GIB}, 1});
  check(disk_visible(&state) == CLEAR);
  measure_(&state, (struct disk_reading){{.available = 6 * GIB}, 5001});
  check(disk_visible(&state) == VERY_LOW);
}

static void dismissal_holds_until_the_next_level_(void)
{
  struct disk_state state = {0};
  measure_(&state, (struct disk_reading){{.available = 20 * GIB}, 1});
  check(disk_visible(&state) == LOW);
  disk_dismiss(&state, LOW);
  measure_(&state, (struct disk_reading){{.available = 11 * GIB}, 5001});
  check(disk_visible(&state) == CLEAR);
  measure_(&state, (struct disk_reading){{.available = 10 * GIB}, 10001});
  check(disk_visible(&state) == VERY_LOW);
  disk_dismiss(&state, VERY_LOW);
  measure_(&state, (struct disk_reading){{.available = 3 * GIB}, 15001});
  check(disk_visible(&state) == CLEAR);
  measure_(&state, (struct disk_reading){{.available = 2 * GIB}, 20001});
  check(disk_visible(&state) == FULL);
  disk_dismiss(&state, FULL);
  measure_(&state, (struct disk_reading){{.available = 0}, 25001});
  check(disk_visible(&state) == CLEAR);
}

static void recovery_needs_an_uninterrupted_minute_(void)
{
  struct disk_state state = {0};
  measure_(&state, (struct disk_reading){{.available = 19 * GIB}, 1});
  measure_(&state, (struct disk_reading){{.available = 25 * GIB}, 5001});
  measure_(&state, (struct disk_reading){{.available = 24 * GIB}, 60001});
  measure_(&state, (struct disk_reading){{.available = 25 * GIB}, 65001});
  measure_(&state, (struct disk_reading){{.available = 25 * GIB}, 125000});
  check(disk_visible(&state) == LOW);
  measure_(&state, (struct disk_reading){{.available = 25 * GIB}, 125001});
  check(disk_visible(&state) == CLEAR);
}

static void undismissed_warning_returns_after_recovery_(void)
{
  struct disk_state state = {0};
  measure_(&state, (struct disk_reading){{.available = 19 * GIB}, 1});
  measure_(&state, (struct disk_reading){{.available = 26 * GIB}, 5001});
  measure_(&state, (struct disk_reading){{.available = 26 * GIB}, 65001});
  check(disk_visible(&state) == CLEAR);
  measure_(&state, (struct disk_reading){{.available = 19 * GIB}, 70001});
  check(disk_visible(&state) == LOW);
}

static void dismissed_level_returns_only_after_space_doubles_(void)
{
  struct disk_state state = {0};
  measure_(&state, (struct disk_reading){{.available = 9 * GIB}, 1});
  disk_dismiss(&state, VERY_LOW);
  measure_(&state, (struct disk_reading){{.available = 19 * GIB}, 5001});
  measure_(&state, (struct disk_reading){{.available = 19 * GIB}, 65001});
  measure_(&state, (struct disk_reading){{.available = 9 * GIB}, 70001});
  check(disk_visible(&state) == CLEAR);

  measure_(&state, (struct disk_reading){{.available = 50 * GIB}, 75001});
  check(disk_visible(&state) == CLEAR);
  measure_(&state, (struct disk_reading){{.available = 50 * GIB}, 135001});
  measure_(&state, (struct disk_reading){{.available = 6 * GIB}, 140001});
  check(disk_visible(&state) == VERY_LOW);
}

static void full_disk_warns_again_after_a_short_recovery_(void)
{
  struct disk_state state = {0};
  measure_(&state, (struct disk_reading){{.available = 1 * GIB}, 1});
  disk_dismiss(&state, FULL);
  measure_(&state, (struct disk_reading){{.available = 3 * GIB}, 5001});
  measure_(&state, (struct disk_reading){{.available = 3 * GIB}, 65001});
  check(disk_visible(&state) == CLEAR);
  measure_(&state, (struct disk_reading){{.available = 1 * GIB}, 70001});
  check(disk_visible(&state) == FULL);
}

static void undismissed_warning_steps_down_as_space_returns_(void)
{
  struct disk_state state = {0};
  measure_(&state, (struct disk_reading){{.available = 1 * GIB}, 1});
  measure_(&state, (struct disk_reading){{.available = 5 * GIB}, 5001});
  measure_(&state, (struct disk_reading){{.available = 5 * GIB}, 65001});
  check(disk_visible(&state) == VERY_LOW);
}

static void running_out_of_files_counts_as_full_(void)
{
  struct disk_state state = {0};
  const struct space crowded = {.total = 15 * GIB,
                                .available = 14 * GIB,
                                .files = 1000000,
                                .files_available = 50000};
  disk_update(&state, (struct disk_reading){crowded, 1});
  check(disk_visible(&state) == FULL);
  char* text = disk_message((struct disk_warning){"/tmp", FULL, crowded});
  check(text && !strcmp(text, "/tmp almost full, too many files"));
  free(text);
}

static void messages_name_the_disk_and_what_is_left_(void)
{
  char* text = disk_message(
      (struct disk_warning){"/", VERY_LOW, {500 * GIB, 6 * GIB, 0, 0}});
  check(text && !strcmp(text, "disk very low, under 10 GB left"));
  free(text);
  text =
      disk_message((struct disk_warning){"/boot", FULL, {GIB, GIB / 20, 0, 0}});
  check(text && !strcmp(text, "/boot almost full, under 102 MB left"));
  free(text);
}

int main(void)
{
  scales_down_but_caps_large_disks_();
  half_full_small_disk_stays_quiet_();
  sudden_drop_reports_only_the_worst_level_();
  dismissal_holds_until_the_next_level_();
  recovery_needs_an_uninterrupted_minute_();
  undismissed_warning_returns_after_recovery_();
  dismissed_level_returns_only_after_space_doubles_();
  full_disk_warns_again_after_a_short_recovery_();
  undismissed_warning_steps_down_as_space_returns_();
  running_out_of_files_counts_as_full_();
  messages_name_the_disk_and_what_is_left_();
}
