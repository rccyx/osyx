#include "app/notification.hpp"

#include <glib-object.h>
#include <libnotify/notify.h>

namespace clock_app {
void notify_complete()
{
  if (notify_init("clock") == 0) {
    return;
  }
  auto* notification = notify_notification_new("Timer complete", nullptr, "clock");
  if (notification != nullptr) {
    GError* error = nullptr;
    (void)notify_notification_show(notification, &error);
    if (error != nullptr) {
      g_error_free(error);
    }
    g_object_unref(notification);
  }
  notify_uninit();
}
}
