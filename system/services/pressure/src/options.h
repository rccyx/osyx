#ifndef PRESSURE_OPTIONS_H
#define PRESSURE_OPTIONS_H
#include "settings.h"

struct pressure_options
{
  // how much of each is in use, in percent
  struct limit processor, memory;
};

extern const struct pressure_options PRESSURE_DEFAULTS;
struct section pressure_section(struct pressure_options* values);
#endif
