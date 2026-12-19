#include "devices.h"

#include <ctype.h>
#include <errno.h> // IWYU pragma: keep
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <systemd/sd-device.h>

static const char* attribute_(sd_device* device, const char* key)
{
  const char* value;
  return sd_device_get_sysattr_value(device, key, &value) < 0 ? "" : value;
}

static bool excluded_(const char* list, const char* id)
{
  while (*list) {
    const size_t length = strcspn(list, ",");
    if (strlen(id) == length && !strncasecmp(list, id, length))
      return true;
    list += length;
    if (*list)
      ++list;
  }
  return false;
}

static char* product_(sd_device* d)
{
  const char* vendor = attribute_(d, "manufacturer");
  const char* product = attribute_(d, "product");
  if (!*product)
    return strdup("usb device");
  char* name = NULL;
  if (!*vendor || strcasestr(product, vendor))
    name = strdup(product);
  else if (asprintf(&name, "%s %s", vendor, product) < 0)
    return NULL;
  if (name)
    for (char* p = name; *p; ++p)
      *p = *p == '_' ? ' ' : (char)tolower((unsigned char)*p);
  return name;
}

static char* dock_(const char* port)
{
  // ports below the same external hub share a prefix such as 1-2
  const char* dot = strchr(port, '.');
  return dot ? strndup(port, (size_t)(dot - port)) : strdup(port);
}

static void release_(struct device* d)
{
  free(d->id);
  free(d->name);
  free(d->dock);
}

static int remember_(struct devices* devices, struct device candidate)
{
  struct device* items =
      reallocarray(devices->items, devices->count + 1, sizeof(*items));
  if (!items) {
    release_(&candidate);
    return -ENOMEM;
  }
  devices->items = items;
  candidate.present = true;
  const bool baseline = !devices->initialized;
  candidate.activity = (struct activity){.kind = PERIPHERAL,
                                         .up = baseline,
                                         .announced = baseline};
  items[devices->count++] = candidate;
  return 0;
}

static int visit_(struct devices* devices, sd_device* raw)
{
  const char* type;
  const char* port;
  if (sd_device_get_devtype(raw, &type) < 0 || strcmp(type, "usb_device") ||
      sd_device_get_sysname(raw, &port) < 0)
    return 0;
  char* id = NULL;
  if (asprintf(&id, "%s:%s@%s", attribute_(raw, "idVendor"),
               attribute_(raw, "idProduct"), port) < 0)
    return -ENOMEM;
  for (size_t i = 0; i < devices->count; i++) {
    if (!strcmp(devices->items[i].id, id)) {
      devices->items[i].present = true;
      free(id);
      return 0;
    }
  }
  struct device d = {.id = id,
                     .name = product_(raw),
                     .dock = dock_(port),
                     .behind_hub = strchr(port, '.') != NULL,
                     .internal = !strcmp(attribute_(raw, "removable"), "fixed"),
                     .hub = !strcmp(attribute_(raw, "bDeviceClass"), "09")};
  if (!d.name || !d.dock) {
    release_(&d);
    return -ENOMEM;
  }
  return remember_(devices, d);
}

int scan_devices(struct devices* devices, instant now)
{
  sd_device_enumerator* list = NULL;
  int rc = sd_device_enumerator_new(&list);
  if (rc < 0)
    return rc;
  rc = sd_device_enumerator_add_match_subsystem(list, "usb", 1);
  if (rc < 0)
    goto done;
  for (size_t i = 0; i < devices->count; i++)
    devices->items[i].present = false;
  for (sd_device* d = sd_device_enumerator_get_device_first(list); d;
       d = sd_device_enumerator_get_device_next(list))
  {
    rc = visit_(devices, d);
    if (rc < 0)
      goto done;
  }
  devices->initialized = true;
  for (size_t i = 0; i < devices->count; i++) {
    struct device* d = &devices->items[i];
    detect_device(d, now);
    char* port = strchr(d->id, '@');
    if (port) {
      *port = 0;
      d->excluded = (d->internal && devices->config->internal) ||
                    (d->hub && devices->config->hubs) ||
                    excluded_(devices->config->exclude, d->id);
      *port = '@';
    }
  }
done:
  sd_device_enumerator_unref(list);
  return rc;
}

void prune_devices(struct devices* devices, instant now)
{
  for (size_t i = devices->count; i > 0; i--) {
    struct device* d = &devices->items[i - 1];
    if (!d->present && d->retire && now >= d->retire) {
      release_(d);
      *d = devices->items[--devices->count];
    }
  }
}

void free_devices(struct devices* devices)
{
  for (size_t i = 0; i < devices->count; i++)
    release_(&devices->items[i]);
  free(devices->items);
}
