#include "options.h"

#include <stdint.h>
#include <string.h>

enum
{
  DAY = 86400
};

// only our own apps are allowed, a person adds theirs
static const struct herald_options DEFAULTS = {
    .show_for = 5,
    .keep_for = 30 * DAY,
    .dnd = {.items = {{.name = "work",
                       .allow = {"asryx", "reminders", "clock"},
                       .allowed = 3},
                      {.name = "sleep",
                       .allow = {"reminders", "clock"},
                       .allowed = 2}},
            .count = 2}};

static const struct option OPTIONS[] = {
    {FIELD(struct herald_options, show_for), .kind = DURATION, .range = {1, 60},
     .expects = "has to be a time from \"1s\" to \"60s\""},
    {FIELD(struct herald_options, keep_for), .kind = DURATION,
     .range = {DAY, 3650 * DAY},
     .expects = "has to be a time from \"1d\" to \"3650d\""}};

static const char* read_allowed_(toml_datum_t list, struct dnd_type* type)
{
  if (list.type != TOML_ARRAY)
    return "needs an allow that's a list of names, like [\"clock\"]";
  if (list.u.arr.size > MAX_ALLOWED)
    return "allows more than 64 apps";
  for (int32_t i = 0; i < list.u.arr.size; i++) {
    const toml_datum_t app = list.u.arr.elem[i];
    if (app.type != TOML_STRING)
      return "needs an allow that's a list of names, like [\"clock\"]";
    if (app.u.str.len >= NAME_BYTES)
      return "allows an app with a name that's too long";
    stpcpy(type->allow[i], app.u.str.ptr);
  }
  type->allowed = (size_t)list.u.arr.size;
  return NULL;
}

static const char* read_type_(toml_datum_t table, struct dnd_type* type)
{
  for (int32_t i = 0; i < table.u.tab.size; i++)
    if (strcmp(table.u.tab.key[i], "allow") != 0)
      return "only has allow, nothing else";
  const toml_datum_t allow = toml_get(table, "allow");
  return allow.type == TOML_UNKNOWN ? NULL : read_allowed_(allow, type);
}

static struct dnd_type* place_(struct dnd_types* types, const char* name)
{
  for (size_t i = 0; i < types->count; i++)
    if (!strcmp(types->items[i].name, name))
      return &types->items[i];
  return types->count < MAX_TYPES ? &types->items[types->count++] : NULL;
}

static const char* read_member_(struct entry member, void* values)
{
  struct herald_options* options = values;
  if (member.value.type != TOML_TABLE)
    return "has to be a section, like [dnd.work]";
  if (!strcmp(member.name, DND_OFF) || !strcmp(member.name, DND_ON))
    return "is a name dnd uses itself";
  if (!*member.name || strlen(member.name) >= NAME_BYTES)
    return "is a name that's empty or too long";
  struct dnd_type* type = place_(&options->dnd, member.name);
  if (!type)
    return "is one type too many, there can be 16";
  // work and sleep start from nothing too when the file has them
  *type = (struct dnd_type){0};
  stpcpy(type->name, member.name);
  return read_type_(member.value, type);
}

struct section herald_section(struct herald_options* values)
{
  return (struct section){.name = "notifications",
                          .options = OPTIONS,
                          .count = sizeof(OPTIONS) / sizeof(*OPTIONS),
                          .defaults = &DEFAULTS,
                          .values = values,
                          .size = sizeof(*values),
                          .group = "dnd",
                          .read_member = read_member_};
}
