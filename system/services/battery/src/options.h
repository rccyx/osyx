#ifndef BATTERY_OPTIONS_H
#define BATTERY_OPTIONS_H
#include "settings.h"

enum
{
  MAX_LEVELS = 16
};

struct battery_options
{
  // the percentages that get a card, highest first. the first zero ends them
  unsigned levels[MAX_LEVELS + 1];
  // a card when the charger goes in or out
  bool charger;
};

extern const struct battery_options BATTERY_DEFAULTS;
struct section battery_section(struct battery_options* values);
#endif
