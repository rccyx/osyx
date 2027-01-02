#include "options.h"

#include <stdint.h>

const struct battery_options BATTERY_DEFAULTS = {
    .levels = {50, 20, 15, 10, 5, 1},
    .charger = true};

static bool read_levels_(toml_datum_t value, void* field)
{
  unsigned* levels = field;
  if (value.type != TOML_ARRAY || value.u.arr.size > MAX_LEVELS)
    return false;
  int64_t previous = 101;
  for (int32_t i = 0; i < value.u.arr.size; i++) {
    const toml_datum_t level = value.u.arr.elem[i];
    if (level.type != TOML_INT64 || level.u.int64 < 1 ||
        level.u.int64 >= previous)
      return false;
    previous = level.u.int64;
    levels[i] = (unsigned)previous;
  }
  // the defaults can be longer than what the person wrote
  for (int32_t i = value.u.arr.size; i <= MAX_LEVELS; i++)
    levels[i] = 0;
  return true;
}

static const struct option OPTIONS[] = {
    {FIELD(struct battery_options, levels), .kind = SPECIAL,
     .expects = "has to be a list of percentages, highest first, like "
                "[50, 20, 10]",
     .read = read_levels_},
    {FIELD(struct battery_options, charger), .kind = SWITCH}};

struct section battery_section(struct battery_options* values)
{
  return (struct section){.name = "battery",
                          .options = OPTIONS,
                          .count = sizeof(OPTIONS) / sizeof(*OPTIONS),
                          .defaults = &BATTERY_DEFAULTS,
                          .values = values,
                          .size = sizeof(*values)};
}
