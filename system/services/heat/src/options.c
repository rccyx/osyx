#include "options.h"

static const struct heat_options DEFAULTS = {
    .warning = {.above = 80, .seconds = 10},
    .critical = {.above = 95, .seconds = 10}};

static const struct option OPTIONS[] = {
    {FIELD(struct heat_options, warning), .kind = HEAT_LIMIT,
     .range = {30, 150},
     .expects = "has to be like { above = \"80C\", for = \"10s\" }, from "
                "30C to 150C and up to an hour"},
    {FIELD(struct heat_options, critical), .kind = HEAT_LIMIT,
     .range = {30, 150},
     .expects = "has to be like { above = \"95C\", for = \"10s\" }, from "
                "30C to 150C and up to an hour"}};

static const char* conflict_(const void* values)
{
  const struct heat_options* options = values;
  return options->critical.above > options->warning.above
             ? NULL
             : "needs a critical that's hotter than its warning";
}

struct section heat_section(struct heat_options* values)
{
  return (struct section){.name = "heat",
                          .options = OPTIONS,
                          .count = sizeof(OPTIONS) / sizeof(*OPTIONS),
                          .defaults = &DEFAULTS,
                          .values = values,
                          .size = sizeof(*values),
                          .conflict = conflict_};
}
