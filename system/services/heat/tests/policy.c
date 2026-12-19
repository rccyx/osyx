#include "policy.h"

#include "check.h"

#include <string.h>

static struct heat_reading sample_(int millidegrees, time_t seconds)
{
  return (struct heat_reading){.time.tv_sec = seconds,
                               .millidegrees = millidegrees};
}

static void ignores_short_spikes_(void)
{
  struct heat_state state = {.threshold = 80, .rearm = 75, .duration = 10};
  check(!heat_update(&state, sample_(100000, 0)));
  check(!heat_update(&state, sample_(100000, 5)));
  check(!heat_update(&state, sample_(79999, 6)));
  check(!heat_update(&state, sample_(80000, 7)));
  check(!heat_update(&state, sample_(80000, 16)));
  check(heat_update(&state, sample_(80000, 17)));
}

static void notifies_once_and_rearms_(void)
{
  struct heat_state state = {.threshold = 80, .rearm = 75, .duration = 10};
  check(!heat_update(&state, sample_(80000, 20)));
  check(!heat_update(&state, sample_(85000, 29)));
  check(heat_update(&state, sample_(82000, 30)));
  check(!heat_update(&state, sample_(100000, 600)));
  check(!heat_update(&state, sample_(79000, 601)));
  check(!heat_update(&state, sample_(81000, 602)));
  check(!heat_update(&state, sample_(81000, 612)));
  check(!heat_update(&state, sample_(74000, 613)));
  check(!heat_update(&state, sample_(75000, 622)));
  check(!heat_update(&state, sample_(74000, 623)));
  check(!heat_update(&state, sample_(74000, 633)));
  check(!heat_update(&state, sample_(80000, 634)));
  check(heat_update(&state, sample_(80000, 644)));
}

static void requires_the_full_duration_(void)
{
  struct heat_state state = {.threshold = 80, .rearm = 75, .duration = 10};
  struct heat_reading reading = sample_(80000, 0);
  reading.time.tv_nsec = 500000000;
  check(!heat_update(&state, reading));
  reading.time.tv_sec = 10;
  reading.time.tv_nsec = 499999999;
  check(!heat_update(&state, reading));
  ++reading.time.tv_nsec;
  check(heat_update(&state, reading));
}

static void reports_the_current_temperature_(void)
{
  struct heat_state state = {.threshold = 80, .rearm = 75, .duration = 10};
  check(!heat_update(&state, sample_(80000, 0)));
  const struct heat_reading current = sample_(83725, 10);
  check(heat_update(&state, current));
  char* body = heat_message(current.millidegrees);
  check(body && strstr(body, "84°C"));
  free(body);
}

static void clears_extreme_heat_only_after_cooling_(void)
{
  struct heat_state s = {.threshold = 95, .rearm = 90, .duration = 10};
  check(!heat_update(&s, sample_(95000, 1)));
  check(!heat_update(&s, sample_(95000, 10)));
  check(heat_update(&s, sample_(95000, 11)));
  heat_update(&s, sample_(89000, 12));
  heat_update(&s, sample_(90000, 21));
  heat_update(&s, sample_(89999, 22));
  heat_update(&s, sample_(89999, 31));
  check(s.phase == COOLING);
  heat_update(&s, sample_(89999, 32));
  check(s.phase == COOL);
}

int main(void)
{
  clears_extreme_heat_only_after_cooling_();
  ignores_short_spikes_();
  notifies_once_and_rearms_();
  requires_the_full_duration_();
  reports_the_current_temperature_();
}
