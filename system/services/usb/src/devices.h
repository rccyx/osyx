#ifndef USB_DEVICES_H
#define USB_DEVICES_H
#include "changes.h"
#include "settings.h"

struct device
{
  char* id;
  char* name;
  char* dock;
  bool present, excluded, behind_hub, internal, hub;
  instant since, due, retire;
  struct activity activity;
  enum change change;
};

struct devices
{
  struct device* items;
  size_t count;
  bool initialized;
  const struct settings* config;
};

__attribute__((warn_unused_result)) int scan_devices(struct devices* devices,
                                                     instant now);
void prune_devices(struct devices* devices, instant now);
void free_devices(struct devices* devices);
void detect_device(struct device* device, instant now);
instant update_devices(struct devices* devices, instant now);
size_t group_devices(struct devices* devices, const struct device* first);
#endif
