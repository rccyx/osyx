#include "devices.h"

#include <string.h>

void detect_device(struct device* d, instant now)
{
  if (d->present)
    d->retire = 0;
  else if (!d->retire)
    d->retire = now + 310000;
  if (d->present == d->activity.up) {
    d->due = 0;
    return;
  }
  if (!d->due) {
    d->since = now;
    // leave the full enumeration window open for siblings behind a hub
    d->due = now + (!d->present ? 1500 : d->behind_hub ? 1000 : 750);
  }
}

static void align_dock_(struct devices* devices, struct device* first)
{
  // wait for siblings in this batch, without delaying unrelated ports
  for (size_t i = 0; i < devices->count; i++) {
    const struct device* other = &devices->items[i];
    if (!other->excluded && other->due && first->present == other->present &&
        !strcmp(first->dock, other->dock) &&
        other->since - first->since <= 1000 && other->due > first->due &&
        other->due <= first->since + 2500)
      first->due = other->due;
  }
}

instant update_devices(struct devices* devices, instant now)
{
  instant next = 0;
  for (size_t i = 0; i < devices->count; i++) {
    struct device* d = &devices->items[i];
    if (d->due)
      align_dock_(devices, d);
  }
  for (size_t i = 0; i < devices->count; i++) {
    struct device* d = &devices->items[i];
    d->change = SILENT;
    if (d->due && now >= d->due) {
      d->change =
          observe(&d->activity, (struct transition){d->present, d->since, now});
      d->due = 0;
    }
    else if (!d->due)
      d->change = settle(&d->activity, now);
    if (d->excluded)
      d->change = SILENT;
    next = earlier(next, d->due ? d->due : pending_change(&d->activity));
    next = earlier(next, d->retire);
  }
  return next;
}

size_t group_devices(struct devices* devices, const struct device* first)
{
  const enum change change = first->change;
  size_t count = 0;
  for (size_t i = 0; i < devices->count; i++) {
    struct device* d = &devices->items[i];
    if (d->change == change && !strcmp(first->dock, d->dock)) {
      d->change = SILENT;
      ++count;
    }
  }
  return count;
}
