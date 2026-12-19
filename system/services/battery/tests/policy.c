#include "policy.h"

#include "check.h"
#include "settings.h"

#include <math.h>
#include <string.h>

static const char* discharge_(struct battery_state* state, double percentage)
{
  return battery_update(state,
                        (struct battery_reading){.mode = BATTERY_DISCHARGING,
                                                 .percentage = percentage});
}

static void alerts_once_per_threshold_(void)
{
  const struct settings config = defaults();
  struct battery_state state = {.levels = config.levels};
  const struct
  {
    double percentage;
    const char* title;
  } levels[] = {{50, "battery"},         {20, "battery low"},
                {15, "battery low"},     {10, "battery very low"},
                {5, "battery critical"}, {1, "battery critical"}};
  check(!discharge_(&state, 50.01));
  for (size_t i = 0; i < sizeof(levels) / sizeof(levels[0]); ++i) {
    const double percentage = levels[i].percentage;
    const char* title = discharge_(&state, percentage);
    check(title && !strcmp(title, levels[i].title));
    struct battery_reading reading = {.mode = BATTERY_DISCHARGING,
                                      .percentage = percentage};
    check(battery_warning(&state, reading) ==
          (percentage <= 20 ? state.last_threshold : 0));
    reading.external = true;
    check(!battery_warning(&state, reading));
    check(!discharge_(&state, percentage));
    check(!discharge_(&state, percentage - 0.1));
  }
}

static void skips_intermediate_levels_and_ignores_rebounds_(void)
{
  const struct settings config = defaults();
  struct battery_state state = {.levels = config.levels};
  const char* title = discharge_(&state, 14);
  check(title && !strcmp(title, "battery low"));
  check(!discharge_(&state, 14));
  title = discharge_(&state, 0);
  check(title && !strcmp(title, "battery critical"));
  check(!discharge_(&state, 20));
}

static void rearms_only_after_charging_or_removal_(void)
{
  const struct settings config = defaults();
  struct battery_state state = {.levels = config.levels};
  check(discharge_(&state, 5));
  check(
      !battery_update(&state, (struct battery_reading){.mode = BATTERY_IDLE}));
  check(!discharge_(&state, 5));
  check(!battery_update(&state,
                        (struct battery_reading){.mode = BATTERY_CHARGING}));
  check(discharge_(&state, 4));
  check(!battery_update(&state,
                        (struct battery_reading){.mode = BATTERY_ABSENT}));
  check(discharge_(&state, 4));
}

static void invalid_readings_leave_alerts_armed_(void)
{
  const struct settings config = defaults();
  struct battery_state state = {.levels = config.levels};
  check(!discharge_(&state, NAN));
  check(!discharge_(&state, -1));
  check(!discharge_(&state, 101));
  check(discharge_(&state, 1));
}

int main(void)
{
  alerts_once_per_threshold_();
  skips_intermediate_levels_and_ignores_rebounds_();
  rearms_only_after_charging_or_removal_();
  invalid_readings_leave_alerts_armed_();
}
