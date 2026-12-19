#include "policy.h"

#include <stddef.h>

char* battery_update(struct battery_state* state,
                     struct battery_reading reading)
{
  switch (reading.mode) {
    case BATTERY_ABSENT:
    case BATTERY_CHARGING:
      state->last_threshold = 0;
      return NULL;
    case BATTERY_IDLE:
      return NULL;
    case BATTERY_DISCHARGING:
      break;
  }

  if (!(reading.percentage >= 0 && reading.percentage <= 100))
    return NULL;
  unsigned crossed = 0;
  for (size_t i = 0; i < 16 && state->levels[i]; ++i)
    if (reading.percentage <= state->levels[i])
      crossed = state->levels[i];
  if (!crossed || (state->last_threshold && crossed >= state->last_threshold))
    return NULL;
  state->last_threshold = crossed;
  if (crossed <= 5)
    return "battery critical";
  if (crossed <= 10)
    return "battery very low";
  if (crossed <= 20)
    return "battery low";
  return "battery";
}

unsigned battery_warning(const struct battery_state* state,
                         struct battery_reading reading)
{
  if (reading.external || reading.mode != BATTERY_DISCHARGING ||
      !(reading.percentage >= 0 && reading.percentage <= 20))
    return 0;
  return state->last_threshold <= 20 ? state->last_threshold : 0;
}

enum change power_update(struct battery_state* state, struct transition event)
{
  if (!state->initialized) {
    state->power =
        (struct activity){.kind = POWER, .up = event.up, .announced = event.up};
    state->initialized = true;
  }
  if (event.up == state->power.up) {
    state->deadline = 0;
    return settle(&state->power, event.now);
  }
  if (!state->deadline) {
    state->since = event.since;
    state->deadline = event.since + (event.up ? 1000 : 3000);
  }
  if (event.now < state->deadline)
    return SILENT;
  state->deadline = 0;
  event.since = state->since;
  return observe(&state->power, event);
}

bool charge_reached(struct battery_state* state, struct battery_reading reading)
{
  if (!reading.external || reading.mode == BATTERY_ABSENT) {
    state->charged = false;
    state->retry = 0;
    return false;
  }
  if (!(reading.percentage >= 0 && reading.percentage <= 100))
    return false;
  // allow a manual override above 80% until the next charging cycle.
  if (reading.percentage < 80) {
    state->charged = false;
    state->retry = 0;
    return false;
  }
  if (state->charged || reading.mode != BATTERY_CHARGING)
    return false;
  return true;
}
