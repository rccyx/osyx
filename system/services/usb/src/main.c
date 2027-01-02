#include "devices.h"
#include "options.h"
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
  const struct usb_options* options = devices->options;
  for (size_t i = 0; i < devices->count; i++) {
    struct device* d = &devices->items[i];
    if (d->change == SILENT)
      continue;
    const bool added = d->change == ARRIVED;
    const size_t count = group_devices(devices, d);
    if (!(added ? options->plugged_in : options->unplugged))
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

struct watcher
{
  struct session session;
  struct usb_options options;
};

static int run_(struct watcher* watcher, sd_device_monitor* monitor)
{
  struct session* s = &watcher->session;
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
  struct devices devices = {.options = &watcher->options};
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
  struct watcher watcher;
  int rc = session_open(&watcher.session, usb_section(&watcher.options));
  sd_device_monitor* monitor = NULL;
  if (rc >= 0)
    rc = sd_device_monitor_new(&monitor);
  if (rc >= 0)
    rc = run_(&watcher, monitor);
  sd_device_monitor_unref(monitor);
  return session_close(&watcher.session, rc);
}
