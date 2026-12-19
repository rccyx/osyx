#include "changes.h"

#include <stddef.h>

void record_change(struct activity* state, instant now)
{
  if (now >= state->quiet_until)
    state->quiet_ms = 0;
  unsigned count = 1;
  for (size_t i = 7; i > 0; --i) {
    state->transitions[i] = state->transitions[i - 1];
    if (state->transitions[i] && now - state->transitions[i] < 60000)
      ++count;
  }
  state->transitions[0] = now;
  const instant delay = count >= 8   ? 300000
                        : count >= 5 ? 120000
                        : count >= 3 ? 60000
                                     : 0;
  // aging out of the sliding window mustn't unmute an ongoing burst
  if (delay > state->quiet_ms)
    state->quiet_ms = delay;
  if (state->quiet_ms)
    state->quiet_until = now + state->quiet_ms;
}

static bool unstable_(struct activity* state, instant now)
{
  if (state->kind != POWER && state->kind != INTERNET)
    return false;
  const instant window = state->kind == POWER ? 120000 : 300000;
  state->losses[2] = state->losses[1];
  state->losses[1] = state->losses[0];
  state->losses[0] = now;
  if (state->unstable || !state->losses[2] || now - state->losses[2] > window)
    return false;
  state->unstable = true;
  return true;
}

static enum change announce_(struct activity* state)
{
  state->failure_due = 0;
  state->correction = false;
  if (state->up == state->announced)
    return SILENT;
  state->previous = state->announced;
  state->announced = state->up;
  return state->up ? ARRIVED : LOST;
}

enum change settle(struct activity* state, instant now)
{
  if (state->quiet_until && now >= state->quiet_until) {
    state->quiet_until = 0;
    state->quiet_ms = 0;
    if (state->correction)
      return announce_(state);
  }
  if (state->failure_due && now >= state->failure_due)
    return announce_(state);
  return SILENT;
}

enum change observe(struct activity* state, struct transition event)
{
  if (event.up == state->up)
    return settle(state, event.now);
  const instant healthy = state->kind == POWER ? 300000 : 600000;
  if (state->up && event.since - state->transitions[0] >= healthy)
    state->unstable = false;
  state->up = event.up;
  state->failure_due = 0;
  record_change(state, event.now);
  if (!state->up && unstable_(state, event.now)) {
    state->previous = state->announced;
    state->announced = false;
    state->correction = false;
    return UNSTABLE;
  }
  if (!state->quiet_until)
    return announce_(state);
  state->correction = state->announced != state->up;
  if (state->correction && !state->up && state->kind != PERIPHERAL)
    state->failure_due = event.since + 30000;
  return settle(state, event.now);
}

instant pending_change(const struct activity* state)
{
  return earlier(state->failure_due, state->quiet_until);
}
