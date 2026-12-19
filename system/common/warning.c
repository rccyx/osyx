#include "warning.h"

#include <stdio.h>
#include <string.h>
#include <unistd.h>

#define NOTIFICATIONS "org.freedesktop.Notifications"
#define DESKTOP "/org/freedesktop/Notifications"
#define PROPERTIES "org.freedesktop.DBus.Properties"
#define MAKO_PATH "/fr/emersion/Mako"

static void report_(const char* operation, int rc)
{
  if (rc < 0)
    dprintf(STDERR_FILENO, "notifications: %s: %s\n", operation, strerror(-rc));
}

static int closed_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)error;
  struct warning* w = data;
  uint32_t id, reason;
  const int rc = sd_bus_message_read(msg, "uu", &id, &reason);
  if (rc > 0 && w->id == id) {
    w->id = 0;
    // reason 2 is an explicit user dismissal. focus and recovery close by ID.
    w->dismissed = reason == 2;
  }
  return rc;
}

static int modes_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)error;
  struct warning* w = data;
  w->pending = false;
  if (sd_bus_message_is_method_error(msg, NULL)) {
    report_("read Mako modes", -sd_bus_message_get_errno(msg));
    return 0;
  }
  int rc = sd_bus_message_enter_container(msg, 'v', "as");
  if (rc > 0)
    rc = sd_bus_message_enter_container(msg, 'a', "s");
  if (rc <= 0)
    return rc;
  const char* mode;
  bool focused = false;
  while ((rc = sd_bus_message_read(msg, "s", &mode)) > 0)
    if (!strcmp(mode, "focus"))
      focused = true;
  if (rc >= 0)
    w->focused = focused;
  return rc;
}

static int read_modes_(struct warning* w)
{
  const int rc = sd_bus_call_method_async(w->bus, NULL, NOTIFICATIONS,
                                          MAKO_PATH, PROPERTIES, "Get", modes_,
                                          w, "ss", "fr.emersion.Mako", "Modes");
  w->pending = rc >= 0;
  return rc;
}

static int changed_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)msg;
  (void)error;
  struct warning* w = data;
  w->refresh = true;
  return 0;
}

static int owner_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  struct warning* w = data;
  // notification IDs belong to one instance of the desktop daemon.
  w->id = 0;
  w->failed = false;
  return changed_(msg, data, error);
}

static int connect_(struct warning* w)
{
  int rc = sd_bus_open_user(&w->bus);
  if (rc >= 0)
    rc = sd_bus_set_method_call_timeout(w->bus, 2000000);
  if (rc >= 0)
    rc = sd_bus_match_signal_async(w->bus, NULL, NOTIFICATIONS, DESKTOP,
                                   NOTIFICATIONS, "NotificationClosed", closed_,
                                   NULL, w);
  if (rc >= 0)
    rc = sd_bus_match_signal_async(w->bus, NULL, NOTIFICATIONS, MAKO_PATH,
                                   PROPERTIES, "PropertiesChanged", changed_,
                                   NULL, w);
  if (rc >= 0)
    rc = sd_bus_add_match_async(w->bus, NULL,
                                "type='signal',sender='org.freedesktop.DBus',"
                                "interface='org.freedesktop.DBus',"
                                "member='NameOwnerChanged',arg0='" NOTIFICATIONS
                                "'",
                                owner_, NULL, w);
  if (rc < 0)
    w->bus = sd_bus_unref(w->bus);
  return rc;
}

static int sent_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)error;
  struct warning* w = data;
  w->pending = false;
  const int cause = sd_bus_message_get_errno(msg);
  const int rc = cause ? -cause : sd_bus_message_read(msg, "u", &w->id);
  w->failed = rc <= 0;
  report_("show warning", rc);
  return 0;
}

static int cleared_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)data;
  (void)error;
  report_("clear warning", -sd_bus_message_get_errno(msg));
  return 0;
}

void warning_update(struct warning* w, struct warning_event event)
{
  if (!w->bus && (!event.level || w->failed)) {
    if (!event.level)
      w->failed = false;
    return;
  }
  if (!w->bus) {
    const int rc = connect_(w);
    if (rc < 0) {
      w->failed = true;
      report_("connect to session bus", rc);
      return;
    }
    w->refresh = true;
  }
  if (w->pending)
    return;
  if (w->refresh && event.level) {
    w->refresh = false;
    report_("request Mako modes", read_modes_(w));
    return;
  }
  if (w->level != event.level) {
    w->dismissed = false;
    w->failed = false;
  }
  if (!event.level || w->focused) {
    if (w->id) {
      report_("close warning",
              sd_bus_call_method_async(w->bus, NULL, NOTIFICATIONS, DESKTOP,
                                       NOTIFICATIONS, "CloseNotification",
                                       cleared_, NULL, "u", w->id));
      w->id = 0;
    }
    w->level = event.level;
    return;
  }
  if (w->level == event.level && (w->id || w->dismissed || w->failed))
    return;
  w->level = event.level;
  const int rc = sd_bus_call_method_async(
      w->bus, NULL, NOTIFICATIONS, DESKTOP, NOTIFICATIONS, "Notify", sent_, w,
      "susssasa{sv}i", event.app, w->id, "", event.app, event.body, 0, 2,
      "urgency", "y", 2, "category", "s", "osyx.event", 0);
  report_("send warning", rc);
  w->pending = rc >= 0;
}
