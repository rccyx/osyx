#include "upower.h"

#include <errno.h> // IWYU pragma: keep
#include <stdint.h>
#include <string.h>

#define UPOWER "org.freedesktop.UPower"
#define DEVICE UPOWER ".Device"
#define DISPLAY "/org/freedesktop/UPower/devices/DisplayDevice"
#define PROPERTIES "org.freedesktop.DBus.Properties"

enum
{
  TYPE_BATTERY = 2,
  STATE_CHARGING = 1,
  STATE_DISCHARGING = 2,
  STATE_FULLY_CHARGED = 4,
  STATE_PENDING_CHARGE = 5,
};

struct properties
{
  uint32_t type;
  uint32_t state;
  int present;
  double percentage;
};

static int read_property_(sd_bus_message* message, struct properties* reading)
{
  const char* name;
  const int rc = sd_bus_message_read(message, "s", &name);
  if (rc <= 0)
    return rc < 0 ? rc : -EBADMSG;
  if (!strcmp(name, "Type"))
    return sd_bus_message_read(message, "v", "u", &reading->type);
  if (!strcmp(name, "State"))
    return sd_bus_message_read(message, "v", "u", &reading->state);
  if (!strcmp(name, "IsPresent"))
    return sd_bus_message_read(message, "v", "b", &reading->present);
  if (!strcmp(name, "Percentage"))
    return sd_bus_message_read(message, "v", "d", &reading->percentage);
  return sd_bus_message_skip(message, "v");
}

static int parse_properties_(sd_bus_message* message,
                             struct properties* reading)
{
  int rc = sd_bus_message_enter_container(message, 'a', "{sv}");
  if (rc <= 0)
    return rc < 0 ? rc : -EBADMSG;
  while ((rc = sd_bus_message_enter_container(message, 'e', "sv")) > 0) {
    rc = read_property_(message, reading);
    if (rc <= 0)
      return rc < 0 ? rc : -EBADMSG;
    rc = sd_bus_message_exit_container(message);
    if (rc < 0)
      return rc;
  }
  if (rc < 0)
    return rc;
  return sd_bus_message_exit_container(message);
}

static enum battery_mode mode_(const struct properties* reading)
{
  if (!reading->present || reading->type != TYPE_BATTERY)
    return BATTERY_ABSENT;
  if (reading->state == STATE_DISCHARGING)
    return BATTERY_DISCHARGING;
  if (reading->state == STATE_CHARGING ||
      reading->state == STATE_FULLY_CHARGED ||
      reading->state == STATE_PENDING_CHARGE)
    return BATTERY_CHARGING;
  return BATTERY_IDLE;
}

int upower_read(sd_bus* bus, struct battery_reading* reading)
{
  sd_bus_message* reply = NULL;
  int rc = sd_bus_call_method(bus, UPOWER, DISPLAY, PROPERTIES, "GetAll", NULL,
                              &reply, "s", DEVICE);
  if (rc < 0)
    return rc;

  struct properties properties = {.percentage = -1};
  rc = parse_properties_(reply, &properties);
  sd_bus_message_unref(reply);
  if (rc < 0)
    return rc;
  int battery;
  rc = sd_bus_get_property_trivial(bus, UPOWER, "/org/freedesktop/UPower",
                                   UPOWER, "OnBattery", NULL, 'b', &battery);
  if (rc < 0)
    return rc;
  *reading =
      (struct battery_reading){.external = !battery,
                               .charging = properties.state == STATE_CHARGING,
                               .mode = mode_(&properties),
                               .percentage = properties.percentage};
  return 0;
}

static int changed_(sd_bus_message* message, void* userdata,
                    sd_bus_error* error)
{
  (void)message;
  bool* changed = userdata;
  *changed = true;
  (void)error;
  return 0;
}

int upower_subscribe(sd_bus* bus, bool* changed)
{
  int rc = sd_bus_match_signal(bus, NULL, UPOWER, DISPLAY, PROPERTIES,
                               "PropertiesChanged", changed_, changed);
  if (rc < 0)
    return rc;
  rc = sd_bus_match_signal(bus, NULL, UPOWER, "/org/freedesktop/UPower",
                           PROPERTIES, "PropertiesChanged", changed_, changed);
  if (rc < 0)
    return rc;
  // UPower can restart without sending a property change
  return sd_bus_add_match(
      bus, NULL,
      "type='signal',sender='org.freedesktop.DBus',"
      "interface='org.freedesktop.DBus',member='NameOwnerChanged',"
      "arg0='" UPOWER "'",
      changed_, changed);
}
