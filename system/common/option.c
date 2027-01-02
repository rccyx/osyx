#include "option.h"

#include "units.h"

#include <string.h>

static bool within_(struct range range, unsigned value)
{
  return value >= range.low && value <= range.high;
}

static bool read_seconds_(toml_datum_t value, struct slot slot)
{
  unsigned seconds;
  if (value.type != TOML_STRING || !read_duration(value.u.s, &seconds) ||
      !within_(slot.option->range, seconds))
    return false;
  *(unsigned*)slot.field = seconds;
  return true;
}

static bool read_above_(toml_datum_t value, struct slot slot)
{
  unsigned above;
  if (value.type != TOML_STRING)
    return false;
  if (slot.option->kind == HEAT_LIMIT) {
    if (!read_temperature(value.u.s, &above))
      return false;
  }
  else {
    double percent;
    if (!read_percentage(value.u.s, &percent))
      return false;
    above = (unsigned)percent;
    if (percent > above)
      return false;
  }
  if (!within_(slot.option->range, above))
    return false;
  *(unsigned*)slot.field = above;
  return true;
}

// what's left out keeps its default
static bool read_limit_(toml_datum_t value, struct slot slot)
{
  static const struct option FOR = {.kind = DURATION, .range = {1, 3600}};
  struct limit* limit = slot.field;
  if (value.type != TOML_TABLE)
    return false;
  for (int32_t i = 0; i < value.u.tab.size; i++) {
    const char* key = value.u.tab.key[i];
    const toml_datum_t part = value.u.tab.value[i];
    const bool fits =
        !strcmp(key, "above")
            ? read_above_(part, (struct slot){slot.option, &limit->above})
            : !strcmp(key, "for") &&
                  read_seconds_(part, (struct slot){&FOR, &limit->seconds});
    if (!fits)
      return false;
  }
  return true;
}

bool read_option(struct slot slot, toml_datum_t value)
{
  switch (slot.option->kind) {
    case SWITCH:
      if (value.type != TOML_BOOLEAN)
        return false;
      *(bool*)slot.field = value.u.boolean;
      return true;
    case DURATION:
      return read_seconds_(value, slot);
    case SHARE_LIMIT:
    case HEAT_LIMIT:
      return read_limit_(value, slot);
    case SPECIAL:
      return slot.option->read(value, slot.field);
  }
  return false;
}
