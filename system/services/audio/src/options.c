#include "options.h"

static const struct audio_options DEFAULTS = {.speaker = true,
                                              .microphone = true};

static const struct option OPTIONS[] = {
    {FIELD(struct audio_options, speaker), .kind = SWITCH},
    {FIELD(struct audio_options, microphone), .kind = SWITCH}};

struct section audio_section(struct audio_options* values)
{
  return (struct section){.name = "audio",
                          .options = OPTIONS,
                          .count = sizeof(OPTIONS) / sizeof(*OPTIONS),
                          .defaults = &DEFAULTS,
                          .values = values,
                          .size = sizeof(*values)};
}
