#ifndef HEAT_OPTIONS_H
#define HEAT_OPTIONS_H
#include "settings.h"

struct heat_options
{
  // in Celsius
  struct limit warning, critical;
};

struct section heat_section(struct heat_options* values);
#endif
