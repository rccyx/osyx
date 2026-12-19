#include "mako.h"

#include "command.h"

#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#define NOTIFICATIONS "org.freedesktop.Notifications"
#define MAKO_PATH "/fr/emersion/Mako"
#define MAKO "fr.emersion.Mako"

struct selection
{
  char** modes;
  bool enabled;
  sd_bus_error* error;
};

static __attribute__((warn_unused_result)) int
replace_(sd_bus* bus, const struct selection* next)
{
  sd_bus_message* request = NULL;
  int rc = sd_bus_message_new_method_call(bus, &request, NOTIFICATIONS,
                                          MAKO_PATH, MAKO, "SetModes");
  if (rc < 0)
    return rc;

  // SetModes replaces the entire list, including modes held by other clients.
  rc = sd_bus_message_open_container(request, 'a', "s");
  for (char** mode = next->modes; rc >= 0 && mode && *mode; ++mode)
    if (strcmp(*mode, "focus"))
      rc = sd_bus_message_append(request, "s", *mode);
  if (rc >= 0 && next->enabled)
    rc = sd_bus_message_append(request, "s", "focus");
  if (rc >= 0)
    rc = sd_bus_message_close_container(request);
  if (rc >= 0)
    rc = sd_bus_call(bus, request, 0, next->error, NULL);
  sd_bus_message_unref(request);
  return rc;
}

int mako_focus(sd_bus* bus, struct command* command)
{
  command->error.operation = "read Mako modes";
  char** modes = NULL;
  int rc = sd_bus_get_property_strv(bus, NOTIFICATIONS, MAKO_PATH, MAKO,
                                    "Modes", &command->error.bus, &modes);
  if (rc < 0)
    return rc;
  bool active = false;
  for (char** mode = modes; mode && *mode; ++mode)
    if (!strcmp(*mode, "focus"))
      active = true;

  command->active = active;
  if (command->action == TOGGLE || (command->action == ENABLE && !active) ||
      (command->action == DISABLE && active))
  {
    command->error.operation = "update Mako modes";
    rc =
        replace_(bus, &(struct selection){modes, !active, &command->error.bus});
  }

  for (char** mode = modes; mode && *mode; ++mode)
    free(*mode);
  free(modes);
  return rc;
}
