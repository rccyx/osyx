#include "warning.h"

#include <stdio.h>
#include <string.h>
#include <unistd.h>

#define NOTIFICATIONS "org.freedesktop.Notifications"
#define DESKTOP "/org/freedesktop/Notifications"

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
    // reason 2 is an explicit user dismissal. recovery closes by ID.
    w->dismissed = reason == 2;
  }
  return rc;
}

static int owner_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)msg;
  (void)error;
  struct warning* w = data;
  // notification IDs belong to one instance of the desktop daemon.
  w->id = 0;
  w->failed = false;
  return 0;
}

static void connect_(struct warning* w)
{
  int rc = sd_bus_open_user(&w->bus);
  if (rc >= 0)
    rc = sd_bus_set_method_call_timeout(w->bus, 2000000);
  if (rc >= 0)
    rc = sd_bus_match_signal_async(w->bus, NULL, NOTIFICATIONS, DESKTOP,
                                   NOTIFICATIONS, "NotificationClosed", closed_,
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
  w->failed = rc < 0;
  report_("connect to session bus", rc);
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

static void close_(struct warning* w)
{
  if (!w->id)
    return;
  report_("close warning",
          sd_bus_call_method_async(w->bus, NULL, NOTIFICATIONS, DESKTOP,
                                   NOTIFICATIONS, "CloseNotification", cleared_,
                                   NULL, "u", w->id));
  w->id = 0;
}

static void show_(struct warning* w, struct warning_event event)
{
  const int rc = sd_bus_call_method_async(
      w->bus, NULL, NOTIFICATIONS, DESKTOP, NOTIFICATIONS, "Notify", sent_, w,
      "susssasa{sv}i", event.app, w->id, "", event.app, event.body, 0, 1,
      "urgency", "y", 2, 0);
  report_("send warning", rc);
  w->pending = rc >= 0;
}

void warning_update(struct warning* w, struct warning_event event)
{
  if (!w->bus && !event.level)
    w->failed = false;
  else if (!w->bus && !w->failed)
    connect_(w);
  if (!w->bus || w->pending)
    return;
  const bool settled = !event.level || w->id || w->dismissed || w->failed;
  if (w->level == event.level && settled)
    return;
  w->level = event.level;
  w->dismissed = false;
  w->failed = false;
  if (event.level)
    show_(w, event);
  else
    close_(w);
}
