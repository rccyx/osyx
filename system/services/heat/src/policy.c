#include "policy.h"

#include <stdio.h>

static bool reached_(struct timespec now, struct timespec deadline)
{
  return now.tv_sec > deadline.tv_sec ||
         (now.tv_sec == deadline.tv_sec && now.tv_nsec >= deadline.tv_nsec);
}

bool heat_alerted(const struct heat_state* state)
{
  return state->phase == ALERTED || state->phase == COOLING;
}

bool heat_update(struct heat_state* state, struct heat_reading reading)
{
  const bool alerted = heat_alerted(state);
  const int threshold = (int)(alerted ? state->rearm : state->threshold) * 1000;
  const bool hot = reading.millidegrees >= threshold;
  if (hot == alerted) {
    state->phase = alerted ? ALERTED : COOL;
    return false;
  }
  // a brief dip just below the alert threshold shouldn't rearm the warning
  if (state->phase == COOL || state->phase == ALERTED) {
    state->phase = alerted ? COOLING : HEATING;
    state->deadline = reading.time;
    state->deadline.tv_sec += alerted ? 10 : state->duration;
    return false;
  }
  if (!reached_(reading.time, state->deadline))
    return false;
  state->phase = alerted ? COOL : ALERTED;
  return !alerted;
}

char* heat_message(int millidegrees)
{
  char* body = NULL;
  if (asprintf(&body, "cpu temperature is %.0f°C, cool down",
               millidegrees / 1000.0) < 0)
    return NULL;
  return body;
}
