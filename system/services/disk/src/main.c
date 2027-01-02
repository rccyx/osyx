#include "disks.h"
#include "options.h"
#include "session.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static const char MOUNTS[] = "/proc/self/mounts";

struct monitor
{
  struct session session;
  struct disk_options options;
  struct disks disks;
  enum scan_code reported;
};

// warning.c tracks one number, so it carries both the disk and its level
static unsigned key_(size_t index, enum level level)
{
  return (unsigned)index * LEVELS + (unsigned)level;
}

static void acknowledge_(const struct warning* warning, struct disks* disks)
{
  // a dismissal can race with a replacement that is already on screen
  if (!warning->dismissed || warning->id || !warning->level)
    return;
  disk_dismiss(&disks->items[warning->level / LEVELS].state,
               (enum level)(warning->level % LEVELS));
}

static const char* operation_(enum scan_code code)
{
  switch (code) {
    case SCAN_OPEN_FAILED:
      return "open";
    case SCAN_READ_FAILED:
      return "read";
    case SCAN_OUT_OF_MEMORY:
      return "track disks from";
    case SCAN_OK:
      break;
  }
  return "scan";
}

// a failed scan keeps the current warnings and gets another try in 5 seconds.
// each failure is logged once until it changes
static void sample_(struct monitor* monitor, instant now)
{
  const struct scan_status status = scan_disks(&monitor->disks, MOUNTS);
  if (status.code != SCAN_OK && status.code != monitor->reported)
    dprintf(STDERR_FILENO, "disk: %s %s: %s\n", operation_(status.code), MOUNTS,
            strerror(status.errnum));
  monitor->reported = status.code;
  if (status.code != SCAN_OK)
    return;
  for (size_t i = 0; i < monitor->disks.count; i++) {
    struct disk* disk = &monitor->disks.items[i];
    if (!disk->present)
      continue;
    if (disk->errnum && disk->errnum != disk->reported)
      dprintf(STDERR_FILENO, "disk: measure %s: %s\n", disk->path,
              strerror(disk->errnum));
    disk->reported = disk->errnum;
    if (disk->errnum || !disk->space.total)
      continue;
    disk->limits = disk_limits(&monitor->options, disk->space.total);
    disk_update(&disk->state,
                (struct disk_reading){disk->space, disk->limits, now});
  }
}

static void show_(struct warning* warning, const struct disks* disks)
{
  size_t worst = 0;
  enum level level = CLEAR;
  for (size_t i = 0; i < disks->count; i++) {
    const enum level visible = disk_visible(&disks->items[i].state);
    if (visible > level) {
      worst = i;
      level = visible;
    }
  }
  if (level == CLEAR) {
    warning_update(warning, (struct warning_event){0});
    return;
  }
  const struct disk* disk = &disks->items[worst];
  char* body = disk_message(
      (struct disk_warning){disk->path, level, disk->space, disk->limits});
  if (!body) {
    perror("disk: format warning");
    return;
  }
  warning_update(warning,
                 (struct warning_event){"disk", body, key_(worst, level)});
  free(body);
}

// new limits start over, and a warning that was clicked away can come back
static void forget_(struct disks* disks)
{
  for (size_t i = 0; i < disks->count; i++)
    disks->items[i].state = (struct disk_state){0};
}

static int run_(struct monitor* monitor)
{
  struct session* s = &monitor->session;
  instant next = 0;
  for (;;) {
    acknowledge_(&s->warning, &monitor->disks);
    const instant now = monotonic_ms();
    if (s->reload) {
      forget_(&monitor->disks);
      next = now;
    }
    if (!s->sleeping && (s->resumed || now >= next)) {
      sample_(monitor, now);
      next = now + 5000;
    }
    if (!s->sleeping)
      show_(&s->warning, &monitor->disks);
    const int rc =
        session_wait(s, (struct wait_set){.deadline = s->sleeping ? 0 : next});
    if (rc < 0)
      return rc;
  }
}

int main(void)
{
  struct monitor monitor = {0};
  int rc = session_open(&monitor.session, disk_section(&monitor.options));
  if (rc >= 0)
    rc = run_(&monitor);
  free_disks(&monitor.disks);
  return session_close(&monitor.session, rc);
}
