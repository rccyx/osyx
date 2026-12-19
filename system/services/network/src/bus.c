#include "bus.h"

#include <string.h>

#define IWD "net.connman.iwd"
#define NM "org.freedesktop.NetworkManager"

static int refresh_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)error;
  struct backends* b = data;
  // a daemon restart invalidates the snapshot. only kernel routes decide loss
  if (!sd_bus_message_is_method_error(msg, NULL))
    b->refresh = true;
  return 0;
}

static int snapshot_(struct backends* b, const char* name)
{
  const bool iwd = !strcmp(name, IWD);
  const char* path = iwd ? "/" : "/org/freedesktop/NetworkManager";
  const char* interface = iwd ? "org.freedesktop.DBus.ObjectManager" : NM;
  const char* method = iwd ? "GetManagedObjects" : "GetDevices";
  sd_bus_message* request = NULL;
  int rc = sd_bus_message_new_method_call(b->bus, &request, name, path,
                                          interface, method);
  if (rc >= 0)
    rc = sd_bus_message_set_auto_start(request, 0);
  if (rc >= 0)
    rc = sd_bus_call_async(b->bus, NULL, request, refresh_, b, 5000000);
  sd_bus_message_unref(request);
  return rc;
}

static int owner_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)error;
  const char *name, *old, *owner;
  const int rc = sd_bus_message_read(msg, "sss", &name, &old, &owner);
  if (rc <= 0 || !*owner)
    return rc;
  return snapshot_(data, name);
}

int subscribe_backends(struct backends* b)
{
  const char* const matches[] = {
      "type='signal',sender='" IWD "',interface='org.freedesktop.DBus."
      "Properties',member='PropertiesChanged'",
      "type='signal',sender='" IWD
      "',interface='org.freedesktop.DBus.ObjectManager'",
      "type='signal',sender='" NM "',interface='org.freedesktop.DBus."
      "Properties',member='PropertiesChanged'",
      "type='signal',sender='" NM "',member='StateChanged'"};
  for (size_t i = 0; i < sizeof(matches) / sizeof(*matches); ++i) {
    const int rc = sd_bus_add_match(b->bus, NULL, matches[i], refresh_, b);
    if (rc < 0)
      return rc;
  }
  const char* const owners[] = {"type='signal',sender='org.freedesktop.DBus',"
                                "member='NameOwnerChanged',arg0='" IWD "'",
                                "type='signal',sender='org.freedesktop.DBus',"
                                "member='NameOwnerChanged',arg0='" NM "'"};
  for (size_t i = 0; i < 2; i++) {
    const int rc = sd_bus_add_match(b->bus, NULL, owners[i], owner_, b);
    if (rc < 0)
      return rc;
  }
  const int rc = snapshot_(b, IWD);
  return rc < 0 ? rc : snapshot_(b, NM);
}
