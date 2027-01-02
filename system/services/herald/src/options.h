#ifndef HERALD_OPTIONS_H
#define HERALD_OPTIONS_H

#include "dnd.h"
#include "settings.h"

struct herald_options
{
  // both in seconds. how long a card stays on screen when its program doesn't
  // say, and how long in the center
  unsigned show_for, keep_for;
  struct dnd_types dnd;
};

struct section herald_section(struct herald_options* values);
#endif
