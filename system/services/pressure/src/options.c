#include "options.h"

const struct pressure_options PRESSURE_DEFAULTS = {
    .processor = {.above = 98, .seconds = 60},
    .memory = {.above = 95, .seconds = 30}};

static const struct option OPTIONS[] = {
    {FIELD(struct pressure_options, processor), .kind = SHARE_LIMIT,
     .range = {20, 100},
     .expects = "has to be like { above = \"98%\", for = \"60s\" }, from "
                "20% to 100% and up to an hour"},
    {FIELD(struct pressure_options, memory), .kind = SHARE_LIMIT,
     .range = {55, 99},
     .expects = "has to be like { above = \"95%\", for = \"30s\" }, from "
                "55% to 99% and up to an hour"}};

struct section pressure_section(struct pressure_options* values)
{
  return (struct section){.name = "usage",
                          .options = OPTIONS,
                          .count = sizeof(OPTIONS) / sizeof(*OPTIONS),
                          .defaults = &PRESSURE_DEFAULTS,
                          .values = values,
                          .size = sizeof(*values)};
}
