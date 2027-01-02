#include "options.h"

#include "units.h"

#include <string.h>

static const uint64_t GIB = UINT64_C(1) << 30;

const struct disk_options DISK_DEFAULTS = {.low = {0.15, 20 * GIB},
                                           .very_low = {0.075, 10 * GIB},
                                           .full = {0.05, 2 * GIB}};

static bool read_below_(toml_datum_t value, struct room* room)
{
  double percent;
  if (value.type != TOML_STRING || !read_percentage(value.u.s, &percent) ||
      !(percent > 0 && percent < 100))
    return false;
  room->share = percent / 100;
  return true;
}

static bool read_at_most_(toml_datum_t value, struct room* room)
{
  uint64_t bytes;
  if (value.type != TOML_STRING || !read_size(value.u.s, &bytes) || !bytes)
    return false;
  room->bytes = bytes;
  return true;
}

static bool read_room_(toml_datum_t value, void* field)
{
  // what's left out doesn't limit anything
  struct room room = {.share = 1, .bytes = UINT64_MAX};
  bool fits = false;
  if (value.type == TOML_STRING)
    fits = read_below_(value, &room) || read_at_most_(value, &room);
  else if (value.type == TOML_TABLE)
    fits = value.u.tab.size > 0;
  for (int32_t i = 0; fits && value.type == TOML_TABLE && i < value.u.tab.size;
       i++)
  {
    const char* key = value.u.tab.key[i];
    const toml_datum_t part = value.u.tab.value[i];
    fits = !strcmp(key, "below")
               ? read_below_(part, &room)
               : !strcmp(key, "at_most") && read_at_most_(part, &room);
  }
  if (fits)
    *(struct room*)field = room;
  return fits;
}

static const char EXPECTS[] =
    "has to be like \"15%\", \"20GB\" or { below = \"15%\", at_most = "
    "\"20GB\" }";

static const struct option OPTIONS[] = {
    {FIELD(struct disk_options, low), .kind = SPECIAL, .expects = EXPECTS,
     .read = read_room_},
    {FIELD(struct disk_options, very_low), .kind = SPECIAL, .expects = EXPECTS,
     .read = read_room_},
    {FIELD(struct disk_options, full), .kind = SPECIAL, .expects = EXPECTS,
     .read = read_room_}};

struct section disk_section(struct disk_options* values)
{
  return (struct section){.name = "disk",
                          .options = OPTIONS,
                          .count = sizeof(OPTIONS) / sizeof(*OPTIONS),
                          .defaults = &DISK_DEFAULTS,
                          .values = values,
                          .size = sizeof(*values)};
}
