#ifndef SYSTEM_WARNING_H
#define SYSTEM_WARNING_H

#include <stdbool.h>
#include <stdint.h>
#include <systemd/sd-bus.h>

// each service owns one persistent warning. a new threshold supersedes a
// dismissal.
struct warning
{
  sd_bus* bus;
  uint32_t id;
  unsigned level;
  bool focused, dismissed, pending, refresh, failed;
};

struct warning_event
{
  const char* app;
  const char* body;
  unsigned level;
};

// zero clears the current warning. strings are borrowed for this call only.
void warning_update(struct warning* state, struct warning_event event);
#endif
