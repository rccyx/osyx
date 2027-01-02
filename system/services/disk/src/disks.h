#ifndef DISK_DISKS_H
#define DISK_DISKS_H

#include "policy.h"

#include <stddef.h>

enum scan_code
{
  SCAN_OK,
  SCAN_OPEN_FAILED,
  SCAN_READ_FAILED,
  SCAN_OUT_OF_MEMORY
};

struct scan_status
{
  enum scan_code code;
  int errnum;
};

struct disk
{
  // the backing device, or the mount point for a tmpfs
  char* id;
  char* path;
  bool present;
  // why the last measurement failed, zero when space is current
  int errnum, reported;
  struct space space;
  struct limits limits;
  struct disk_state state;
};

// owns its disks. indexes stay valid after a disk goes away
struct disks
{
  struct disk* items;
  size_t count;
};

// measures every filesystem listed in a mount table such as /proc/self/mounts.
// A disk that can't be measured keeps its last space and carries its own error.
// On failure the space and state of every known disk are untouched, and the
// next scan starts clean
__attribute__((warn_unused_result)) struct scan_status
scan_disks(struct disks* disks, const char* table);
void free_disks(struct disks* disks);
#endif
