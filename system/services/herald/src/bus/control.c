#include "bus/bus.h"
#include "callback.h"
#include "herald.h"
#include "report.h"

#include <string.h>

static int get_dnd_(sd_bus* bus, const char* path, const char* interface,
                    const char* property, sd_bus_message* reply, void* data,
                    sd_bus_error* error)
{
  (void)bus;
  (void)path;
  (void)interface;
  (void)property;
  (void)error;
  const struct herald* herald = data;
  return sd_bus_message_append(reply, "s", herald->dnd);
}

static int set_dnd_(sd_bus* bus, const char* path, const char* interface,
                    const char* property, sd_bus_message* value, void* data,
                    sd_bus_error* error)
{
  struct herald* herald = data;
  const char* name;
  const int rc = sd_bus_message_read(value, "s", &name);
  if (rc < 0)
    return rc;
  if (!dnd_exists(&herald->options.dnd, name))
    return sd_bus_error_setf(error, SD_BUS_ERROR_INVALID_ARGS,
                             "there's no \"%s\" in system.toml", name);
  if (!strcmp(name, herald->dnd))
    return HANDLED;
  herald_disturb(herald, name);
  return sd_bus_emit_properties_changed(bus, path, interface, property, NULL);
}

static int get_types_(sd_bus* bus, const char* path, const char* interface,
                      const char* property, sd_bus_message* reply, void* data,
                      sd_bus_error* error)
{
  (void)bus;
  (void)path;
  (void)interface;
  (void)property;
  (void)error;
  const struct herald* herald = data;
  const struct dnd_types* types = &herald->options.dnd;
  int rc = sd_bus_message_open_container(reply, 'a', "s");
  for (size_t i = 0; rc >= 0 && i < types->count; i++)
    rc = sd_bus_message_append(reply, "s", types->items[i].name);
  return rc < 0 ? rc : sd_bus_message_close_container(reply);
}

static int toggle_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  struct herald* herald = data;
  const int rc = window_wake(&herald->window);
  report("start the window", rc);
  if (rc < 0)
    return sd_bus_error_setf(error, SD_BUS_ERROR_FAILED,
                             "the window won't open, the journal says why");
  window_send(&herald->window, "{\"type\":\"center\"}\n");
  return sd_bus_reply_method_return(msg, NULL);
}

const sd_bus_vtable CONTROL_METHODS[] = {
    SD_BUS_VTABLE_START(0),
    // "off", "on" for only what's urgent, or one of the types
    SD_BUS_WRITABLE_PROPERTY("DoNotDisturb", "s", get_dnd_, set_dnd_, 0,
                             SD_BUS_VTABLE_PROPERTY_EMITS_CHANGE |
                                 SD_BUS_VTABLE_UNPRIVILEGED),
    SD_BUS_PROPERTY("Types", "as", get_types_, 0, 0),
    SD_BUS_METHOD("ToggleCenter", NULL, NULL, toggle_,
                  SD_BUS_VTABLE_UNPRIVILEGED),
    SD_BUS_VTABLE_END};
