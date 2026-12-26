#include "policy.h"

#include <stdio.h>
#include <string.h>

static const uint64_t GIB = UINT64_C(1) << 30;

static uint64_t smaller_(uint64_t a, uint64_t b)
{
  return a < b ? a : b;
}

uint64_t disk_limit(enum level level, uint64_t total)
{
  uint64_t limit = 0;
  switch (level) {
    case CLEAR:
    case LEVELS:
      return 0;
    case LOW:
      limit = smaller_(total / 100 * 15, 20 * GIB);
      break;
    case VERY_LOW:
      limit = smaller_(total / 1000 * 75, 10 * GIB);
      break;
    case FULL:
      return smaller_(total / 10, 2 * GIB);
  }
  // anything closer to the last warning would only repeat it
  return limit < 4 * GIB ? 0 : limit;
}

static enum level reached_(struct space space)
{
  const bool crowded = space.files && space.files_available <= space.files / 20;
  if (crowded || space.available <= disk_limit(FULL, space.total))
    return FULL;
  if (space.available <= disk_limit(VERY_LOW, space.total))
    return VERY_LOW;
  return space.available <= disk_limit(LOW, space.total) ? LOW : CLEAR;
}

// leaving a level takes a quarter more room than entering it
static bool roomy_(enum level level, struct space space)
{
  return space.available >= disk_limit(level, space.total) / 4 * 5;
}

static bool crowded_(struct space space)
{
  return space.files && space.files_available < space.files / 16;
}

static enum level milder_(enum level level)
{
  return level == FULL ? VERY_LOW : level == VERY_LOW ? LOW : CLEAR;
}

static void recover_(struct disk_state* state, struct disk_reading reading)
{
  if (!roomy_(state->level, reading.space) ||
      (state->level == FULL && crowded_(reading.space)))
  {
    state->healthy = 0;
    return;
  }
  if (!state->healthy)
    state->healthy = reading.now;
  if (reading.now - state->healthy < 60000)
    return;
  // writes fail at the last level, so its dismissal ends with the episode
  if (state->dismissed == FULL)
    state->dismissed = VERY_LOW;
  state->level = reached_(reading.space);
  state->healthy = 0;
}

void disk_update(struct disk_state* state, struct disk_reading reading)
{
  const enum level level = reached_(reading.space);
  if (level > state->level) {
    state->level = level;
    state->healthy = 0;
  }
  else if (state->level != CLEAR)
    recover_(state, reading);

  // builds swing free space around, so a dismissal holds until it doubles
  while (state->dismissed > state->level && state->dismissed != FULL &&
         reading.space.available / 2 >=
             disk_limit(state->dismissed, reading.space.total))
    state->dismissed = milder_(state->dismissed);
}

void disk_dismiss(struct disk_state* state, enum level level)
{
  if (level > state->dismissed)
    state->dismissed = level;
}

enum level disk_visible(const struct disk_state* state)
{
  return state->level > state->dismissed ? state->level : CLEAR;
}

char* disk_message(struct disk_warning warning)
{
  const char* name = strcmp(warning.path, "/") ? warning.path : "disk";
  const char* severity = warning.level == FULL       ? "almost full"
                         : warning.level == VERY_LOW ? "very low"
                                                     : "running low";
  char* body = NULL;
  int length;
  const double limit = (double)disk_limit(warning.level, warning.space.total);
  const double gib = limit / (double)GIB;
  if (warning.level == FULL && crowded_(warning.space) &&
      roomy_(FULL, warning.space))
    length = asprintf(&body, "%s %s, too many files", name, severity);
  else if (gib < 1)
    length = asprintf(&body, "%s %s, under %.0f MB left", name, severity,
                      gib * 1024);
  else
    length = asprintf(&body, "%s %s, under %.2g GB left", name, severity, gib);
  return length < 0 ? NULL : body;
}
