#include "command.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static const char SERVICE[] = "org.freedesktop.Notifications";
static const char PATH[] = "/org/osyx/Herald";
static const char HERALD[] = "org.osyx.Herald";

struct call
{
  sd_bus* bus;
  struct mode_error error;
};

static int set_(struct call* call, const char* type)
{
  call->error.operation = "change Do Not Disturb";
  return sd_bus_set_property(call->bus, SERVICE, PATH, HERALD, "DoNotDisturb",
                             &call->error.bus, "s", type);
}

static int print_(struct call* call, const char* line)
{
  call->error.operation = "write to stdout";
  return dprintf(STDOUT_FILENO, "%s\n", line) < 0 ? -errno : 0;
}

static int print_active_(struct call* call)
{
  call->error.operation = "read Do Not Disturb";
  char* type = NULL;
  int rc = sd_bus_get_property_string(call->bus, SERVICE, PATH, HERALD,
                                      "DoNotDisturb", &call->error.bus, &type);
  if (rc >= 0)
    rc = print_(call, type);
  free(type);
  return rc;
}

static int print_types_(struct call* call)
{
  call->error.operation = "read the Do Not Disturb types";
  char** types = NULL;
  int rc = sd_bus_get_property_strv(call->bus, SERVICE, PATH, HERALD, "Types",
                                    &call->error.bus, &types);
  for (char** type = types; type && *type; type++) {
    if (rc >= 0)
      rc = print_(call, *type);
    free(*type);
  }
  free(types);
  return rc;
}

int main(int argc, char** argv)
{
  const char* verb = argc > 1 ? argv[1] : "";
  const bool on = !strcmp(verb, "on");
  const bool off = !strcmp(verb, "off");
  const bool status = !strcmp(verb, "status");
  const bool list = !strcmp(verb, "list");
  if (argc > (on ? 3 : 2) || !(on || off || status || list)) {
    dprintf(STDERR_FILENO, "usage: dnd {on [type]|off|status|list}\n");
    return USAGE_ERROR;
  }
  struct call call = {.error.operation = "connect to the session bus"};
  int rc = sd_bus_open_user(&call.bus);
  if (rc >= 0 && status)
    rc = print_active_(&call);
  else if (rc >= 0 && list)
    rc = print_types_(&call);
  else if (rc >= 0)
    rc = set_(&call, argc == 3 ? argv[2] : verb);
  sd_bus_unref(call.bus);
  report_error(&call.error, rc);
  return rc < 0 ? EXIT_FAILURE : EXIT_SUCCESS;
}
