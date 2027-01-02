#include "policy.h"

#include <stdio.h>
#include <string.h>

static const uint64_t GIB = UINT64_C(1) << 30;

static uint64_t bytes_(struct room room, uint64_t total)
{
  const uint64_t share = (uint64_t)((double)total * room.share);
  return share < room.bytes ? share : room.bytes;
}

struct limits disk_limits(const struct disk_options* options, uint64_t total)
{
  return (struct limits){.low = bytes_(options->low, total),
                         .very_low = bytes_(options->very_low, total),
                         .full = bytes_(options->full, total)};
}

static uint64_t limit_(enum level level, const struct limits* limits)
{
  switch (level) {
    case CLEAR:
    case LEVELS:
      return 0;
    case LOW:
      return limits->low;
    case VERY_LOW:
      return limits->very_low;
    case FULL:
      return limits->full;
  }
  return 0;
}

static enum level reached_(const struct disk_reading* reading)
{
  const struct space space = reading->space;
  const struct limits* limits = &reading->limits;
  const bool crowded = space.files && space.files_available <= space.files / 20;
  if (crowded || space.available <= limits->full)
    return FULL;
  if (space.available <= limits->very_low)
    return VERY_LOW;
  return space.available <= limits->low ? LOW : CLEAR;
}

// leaving a level takes a quarter more room than entering it
static bool roomy_(uint64_t available, uint64_t limit)
{
  return available >= limit / 4 * 5;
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
  if (!roomy_(reading.space.available, limit_(state->level, &reading.limits)) ||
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
  state->level = reached_(&reading);
  state->healthy = 0;
}

void disk_update(struct disk_state* state, struct disk_reading reading)
{
  const enum level level = reached_(&reading);
  if (level > state->level) {
    state->level = level;
    state->healthy = 0;
  }
  else if (state->level != CLEAR)
    recover_(state, reading);

  // builds swing free space around, so a dismissal holds until it doubles
  while (state->dismissed > state->level && state->dismissed != FULL &&
         reading.space.available / 2 >=
             limit_(state->dismissed, &reading.limits))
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
  const uint64_t limit = limit_(warning.level, &warning.limits);
  const double gib = (double)limit / (double)GIB;
  if (warning.level == FULL && crowded_(warning.space) &&
      roomy_(warning.space.available, limit))
    length = asprintf(&body, "%s %s, too many files", name, severity);
  else if (gib < 1)
    length = asprintf(&body, "%s %s, under %.0f MB left", name, severity,
                      gib * 1024);
  else
    length = asprintf(&body, "%s %s, under %.2g GB left", name, severity, gib);
  return length < 0 ? NULL : body;
}
