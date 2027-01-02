#ifndef SERVICES_SETTINGS_H
#define SERVICES_SETTINGS_H
#include "notify.h"
#include "option.h"

#include <stdbool.h>
#include <stddef.h>
#include <tomlc17.h>

struct entry
{
  const char* name;
  toml_datum_t value;
};

// what one service has in system.toml. every section also has "enabled"
struct section
{
  const char* name;
  const struct option* options;
  size_t count;
  const void* defaults;
  // only ever changes as a whole, and only when all of it is right
  void* values;
  size_t size;
  // says why the values don't fit together, or NULL when they do
  const char* (*conflict)(const void* values);
  // tables people name themselves, like [dnd.work]. NULL without them
  const char* group;
  // says what's wrong with one, or NULL when nothing is
  const char* (*read_member)(struct entry member, void* values);
};

enum settings_code
{
  SETTINGS_OK = 0,
  // the values are right, but a change needs a restart
  SETTINGS_UNWATCHED,
  SETTINGS_UNREADABLE,
  // the whole file, so every service says so
  SETTINGS_BROKEN,
  // only this section
  SETTINGS_MISTAKEN
};

struct settings_status
{
  enum settings_code code;
  // for UNWATCHED and UNREADABLE
  int errnum;
  // for BROKEN and MISTAKEN, the caller frees it
  char* problem;
  const char* where;
};

struct settings
{
  struct section section;
  char* path;
  // readable after the file was saved, -1 without a watch
  int watch;
  bool enabled;
  // the last refresh brought other values
  bool changed;
};

// a failure leaves the defaults in place, so the service can always go on
__attribute__((warn_unused_result)) struct settings_status
settings_open(struct settings* settings, struct section section);
// reads the file again if it was saved. a failure keeps the running values
__attribute__((warn_unused_result)) struct settings_status
settings_refresh(struct settings* settings);
void settings_close(struct settings* settings);

void settings_log(const char* service, struct settings_status status);
// the card for a problem. it borrows the text, and one about the whole file
// looks the same from every service, so it only shows once
struct notification settings_notice(struct settings_status status);
#endif
