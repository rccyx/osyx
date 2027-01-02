#include "options.h"

static const struct sync_options DEFAULTS = {.restored = true};

static const struct option OPTIONS[] = {
    {.name = "synced",
     .offset = offsetof(struct sync_options, synced),
     .kind = SWITCH},
    {.name = "restored",
     .offset = offsetof(struct sync_options, restored),
     .kind = SWITCH}};

struct section sync_section(struct sync_options* values)
{
  return (struct section){.name = "secrets-sync",
                          .options = OPTIONS,
                          .count = sizeof(OPTIONS) / sizeof(*OPTIONS),
                          .defaults = &DEFAULTS,
                          .values = values,
                          .size = sizeof(*values)};
}
