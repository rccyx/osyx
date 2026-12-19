#include "policy.h"
#include "session.h"
#include "temperature.h"
#include "warning.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

static int monitor_(struct session* s, int sensor)
{
  struct heat_state state = {0};
  struct heat_state extreme = {.threshold = 95, .rearm = 90, .duration = 10};
  instant next = 0;
  for (;;) {
    if (s->resumed) {
      extreme.phase =
          extreme.phase == ALERTED || extreme.phase == COOLING ? ALERTED : COOL;
      next = 0;
    }
    if (s->resumed || state.threshold != s->settings.threshold ||
        state.rearm != s->settings.rearm ||
        state.duration != s->settings.duration)
    {
      const bool alerted = state.phase == ALERTED || state.phase == COOLING;
      state = (struct heat_state){.phase = alerted ? ALERTED : COOL,
                                  .threshold = s->settings.threshold,
                                  .rearm = s->settings.rearm,
                                  .duration = s->settings.duration};
    }
    if (!s->sleeping && monotonic_ms() >= next) {
      struct heat_reading reading;
      if (temperature_read(sensor, &reading.millidegrees) < 0 ||
          clock_gettime(CLOCK_MONOTONIC, &reading.time) < 0)
        return -errno;
      const bool ordinary = heat_update(&state, reading);
      heat_update(&extreme, reading);
      const bool critical =
          extreme.phase == ALERTED || extreme.phase == COOLING;
      if (!critical)
        warning_update(&s->warning, (struct warning_event){0});
      if (ordinary || critical) {
        char* body = heat_message(reading.millidegrees);
        if (body && critical)
          warning_update(&s->warning, (struct warning_event){"heat", body, 1});
        else if (body)
          session_notify(s, (struct notification){.app = "heat",
                                                  .tag = "cpu",
                                                  .body = body,
                                                  .seconds = 5});
        else
          perror("heat: format notification");
        free(body);
      }
      next = monotonic_ms() + 1000;
    }
    const int rc =
        session_wait(s, (struct wait_set){.deadline = s->sleeping ? 0 : next});
    if (rc < 0)
      return rc;
  }
}

int main(void)
{
  const int sensor = temperature_open("/sys/class/hwmon");
  if (sensor < 0) {
    perror("heat: open CPU package sensor");
    return EXIT_FAILURE;
  }
  struct session session;
  int rc = session_open(&session, "heat");
  if (rc >= 0)
    rc = monitor_(&session, sensor);
  close(sensor);
  return session_close(&session, rc);
}
