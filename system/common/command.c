#include "command.h"

#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

enum action parse_action(int argc, char** argv)
{
  const char* verb = argc == 2 ? argv[1] : "";
  if (!strcmp(verb, "on"))
    return ENABLE;
  if (!strcmp(verb, "off"))
    return DISABLE;
  if (!strcmp(verb, "toggle"))
    return TOGGLE;
  if (!strcmp(verb, "status"))
    return STATUS;
  dprintf(STDERR_FILENO, "usage: %s {on|off|toggle|status}\n",
          program_invocation_short_name);
  return INVALID;
}

void report_error(struct mode_error* error, int rc)
{
  if (rc < 0) {
    const char* cause = error->bus.message ? error->bus.message : strerror(-rc);
    dprintf(STDERR_FILENO, "%s: %s: %s", program_invocation_short_name,
            error->operation, cause);
    if (error->cleanup)
      dprintf(STDERR_FILENO, " (cleanup failed: %s)", strerror(error->cleanup));
    dprintf(STDERR_FILENO, "\n");
  }
  sd_bus_error_free(&error->bus);
}

int finish_command(struct command* command, int rc)
{
  struct mode_error* error = &command->error;
  if (rc >= 0 && command->action == STATUS) {
    if (dprintf(STDOUT_FILENO, "%s\n", command->active ? "true" : "false") < 0)
    {
      rc = -errno;
      error->operation = "write status to stdout";
    }
  }
  report_error(error, rc);
  return rc;
}
