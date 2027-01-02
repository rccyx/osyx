#ifndef DISK_POLICY_H
#define DISK_POLICY_H

#include "changes.h"
#include "options.h"

enum level
{
  CLEAR,
  LOW,
  VERY_LOW,
  FULL,
  LEVELS
};

struct space
{
  // bytes and files an unprivileged user can still use. zero files means the
  // filesystem has no fixed file limit
  uint64_t total, available;
  uint64_t files, files_available;
};

// the free bytes that reach each level
struct limits
{
  uint64_t low, very_low, full;
};

struct disk_reading
{
  struct space space;
  struct limits limits;
  instant now;
};

struct disk_state
{
  enum level level, dismissed;
  instant healthy;
};

struct disk_warning
{
  const char* path;
  enum level level;
  struct space space;
  struct limits limits;
};

struct limits disk_limits(const struct disk_options* options, uint64_t total);
void disk_update(struct disk_state* state, struct disk_reading reading);
void disk_dismiss(struct disk_state* state, enum level level);
// the level to show, or CLEAR while a dismissal covers it
enum level disk_visible(const struct disk_state* state);
// the caller frees the text. returns NULL when out of memory
char* disk_message(struct disk_warning warning);
#endif
