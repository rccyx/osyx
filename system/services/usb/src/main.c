#include "devices.h"
#include "session.h"

#include <stdio.h>
#include <stdlib.h>
#include <systemd/sd-device.h>

static int changed_(sd_device_monitor* monitor, sd_device* device, void* data)
{
  (void)monitor;
  (void)device;
  bool* dirty = data;
  *dirty = true;
  return 0;
}

static void report_(struct session* s, struct devices* devices)
{
  for (size_t i = 0; i < devices->count; i++) {
    struct device* d = &devices->items[i];
    if (d->change == SILENT)
      continue;
    const bool added = d->change == ARRIVED;
    const size_t count = group_devices(devices, d);
    if (!(added ? s->settings.connected : s->settings.disconnected))
      continue;
    const char* event = added ? "connected" : "disconnected";
    char* body = NULL;
    const int length = count == 1
                           ? asprintf(&body, "%s %s", d->name, event)
                           : asprintf(&body, "%zu devices %s", count, event);
    if (length < 0) {
      perror("usb: format notice");
      continue;
    }
    session_notify(s, (struct notification){.app = "usb",
                                            .activity = &d->activity,
                                            .tag = count == 1 ? d->id : d->dock,
                                            .body = body,
                                            .seconds = 3,
                                            .transient = true});
    free(body);
  }
}

static int run_(struct session* s, sd_device_monitor* monitor)
{
  bool dirty = true;
  int rc = sd_device_monitor_filter_add_match_subsystem_devtype(monitor, "usb",
                                                                "usb_device");
  if (rc >= 0)
    rc = sd_device_monitor_start(monitor, changed_, &dirty);
  if (rc < 0)
    return rc;
  sd_event* event = sd_device_monitor_get_event(monitor);
  struct pollfd p = {.fd = sd_device_monitor_get_fd(monitor), .events = POLLIN};
  if (p.fd < 0)
    return p.fd;
  struct devices devices = {.config = &s->settings};
  instant wake = 0;
  while (rc >= 0) {
    for (size_t i = 0; i < devices.count; i++)
      session_reconcile(s, &devices.items[i].activity);
    const instant now = monotonic_ms();
    if (s->resumed) {
      wake = now + 5000;
      dirty = true;
    }
    instant next = wake;
    if (!s->sleeping && now >= wake) {
      if (dirty || s->reload) {
        rc = scan_devices(&devices, wake ? wake - 1500 : now);
        if (rc < 0)
          break;
        dirty = false;
      }
      wake = 0;
      prune_devices(&devices, now);
      next = update_devices(&devices, now);
      report_(s, &devices);
    }
    rc = session_wait(s, (struct wait_set){&p, 1, s->sleeping ? 0 : next});
    if (rc >= 0 && p.revents) {
      do {
        rc = sd_event_run(event, 0);
      } while (rc > 0);
    }
  }
  free_devices(&devices);
  return rc;
}

int main(void)
{
  struct session session;
  int rc = session_open(&session, "usb");
  sd_device_monitor* monitor = NULL;
  if (rc >= 0)
    rc = sd_device_monitor_new(&monitor);
  if (rc >= 0)
    rc = run_(&session, monitor);
  sd_device_monitor_unref(monitor);
  return session_close(&session, rc);
}
