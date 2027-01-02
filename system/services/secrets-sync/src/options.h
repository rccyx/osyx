#ifndef SYNC_OPTIONS_H
#define SYNC_OPTIONS_H
#include "settings.h"

struct sync_options
{
  // a card after every sync, and one when it works again after a failure
  bool synced, restored;
};

struct section sync_section(struct sync_options* values);
#endif
