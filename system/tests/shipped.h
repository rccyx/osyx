#ifndef SERVICES_TEST_SHIPPED_H
#define SERVICES_TEST_SHIPPED_H
#include "check.h"
#include "settings.h"

#include <string.h>

// the system.toml people get says what OSyx does without it. every value starts
// at zero, so a line that's missing or says something else fails
static inline void check_shipped(struct section section)
{
  const void* defaults = section.defaults;
  void* nothing = calloc(1, section.size);
  check(nothing);
  section.defaults = nothing;
  struct settings settings;
  check(setenv("XDG_CONFIG_HOME", SHIPPED_CONFIG, 1) == 0);
  const struct settings_status status = settings_open(&settings, section);
  settings_log(section.name, status);
  check(status.code == SETTINGS_OK && settings.enabled);
  check(memcmp(section.values, defaults, section.size) == 0);
  settings_close(&settings);
  free(nothing);
}
#endif
