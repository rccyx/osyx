#ifndef DISK_OPTIONS_H
#define DISK_OPTIONS_H
#include "settings.h"

#include <stdint.h>

// how much free space is too little, whichever of the two is less
struct room
{
  // of the whole disk, from 0 to 1
  double share;
  uint64_t bytes;
};

struct disk_options
{
  struct room low, very_low, full;
};

extern const struct disk_options DISK_DEFAULTS;
struct section disk_section(struct disk_options* values);
#endif
