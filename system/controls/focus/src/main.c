#include "command.h"
#include "mako.h"

#include <stdlib.h>
#include <systemd/sd-bus.h>

int main(int argc, char** argv)
{
  struct command command = {.action = parse_action(argc, argv)};
  if (command.action == INVALID)
    return USAGE_ERROR;

  command.error.operation = "connect to the session bus";
  sd_bus* bus = NULL;
  int rc = sd_bus_open_user(&bus);
  if (rc >= 0)
    rc = mako_focus(bus, &command);
  sd_bus_unref(bus);
  return finish_command(&command, rc) < 0 ? EXIT_FAILURE : EXIT_SUCCESS;
}
