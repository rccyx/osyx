#include "sources.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

struct source
{
  const char* path;
  int* error;
};

static void record_(struct source source, int error)
{
  if (error && error != *source.error)
    dprintf(STDERR_FILENO, "pressure: read %s: %s\n", source.path,
            strerror(error));
  *source.error = error;
}

static int counters_(FILE* f, struct counters* c)
{
  char line[512];
  if (!fgets(line, sizeof(line), f))
    return ferror(f) ? -errno : -ENODATA;
  if (strncmp(line, "cpu ", 4))
    return -EBADMSG;
  enum
  {
    USER,
    NICE,
    SYSTEM,
    IDLE,
    WAIT,
    IRQ,
    SOFTIRQ,
    STEAL,
    FIELDS
  };
  uint64_t ticks[FIELDS];
  char* cursor = line + 4;
  for (size_t i = 0; i < FIELDS; i++) {
    char* end;
    errno = 0;
    ticks[i] = strtoull(cursor, &end, 10);
    if (errno)
      return -errno;
    if (cursor == end)
      return -EBADMSG;
    cursor = end;
  }
  // guest time is already included in user and nice. waiting for IO is idle.
  c->busy =
      ticks[USER] + ticks[NICE] + ticks[SYSTEM] + ticks[IRQ] + ticks[SOFTIRQ];
  c->idle = ticks[IDLE] + ticks[WAIT] + ticks[STEAL];
  return 0;
}

static int available_(FILE* f, double* percent)
{
  char line[256];
  double total = 0;
  while (fgets(line, sizeof(line), f)) {
    const bool first = !strncmp(line, "MemTotal:", 9);
    if (!first && strncmp(line, "MemAvailable:", 13))
      continue;
    char* start = line + (first ? 9 : 13);
    char* end;
    errno = 0;
    const double value = strtod(start, &end);
    if (errno)
      return -errno;
    if (end == start || strncmp(end, " kB", 3))
      return -EBADMSG;
    if (first) {
      total = value;
      continue;
    }
    if (!(total > 0 && value >= 0 && value <= total))
      return -EBADMSG;
    *percent = 100 * value / total;
    return 0;
  }
  return ferror(f) ? -errno : -ENODATA;
}

static int stalls_(FILE* f, double* percent)
{
  char line[256];
  if (!fgets(line, sizeof(line), f))
    return ferror(f) ? -errno : -ENODATA;
  if (strncmp(line, "some avg10=", 11))
    return -EBADMSG;
  char* end;
  errno = 0;
  const double value = strtod(line + 11, &end);
  if (errno)
    return -errno;
  if (end == line + 11 || *end != ' ' || !(value >= 0 && value <= 100))
    return -EBADMSG;
  *percent = value;
  return 0;
}

static struct reading percent_(struct source source,
                               int (*parse)(FILE*, double*))
{
  FILE* f = fopen(source.path, "re");
  double percent = 0;
  const int rc = f ? parse(f, &percent) : -errno;
  if (f)
    fclose(f);
  record_(source, -rc);
  if (rc < 0)
    return (struct reading){.status = UNAVAILABLE};
  return (struct reading){MEASURED, percent};
}

static struct reading busy_(struct sources* sources)
{
  const struct source source = {"/proc/stat", &sources->cpu};
  struct counters current = {0};
  FILE* f = fopen(source.path, "re");
  const int rc = f ? counters_(f, &current) : -errno;
  if (f)
    fclose(f);
  record_(source, -rc);
  struct reading busy = {.status = UNAVAILABLE};
  if (sources->valid && !rc)
    busy = utilization(sources->previous, current);
  sources->previous = current;
  sources->valid = !rc;
  return busy;
}

struct sample read_sources(struct sources* sources)
{
  return (struct sample){
      .busy = busy_(sources),
      .waiting = percent_(
          (struct source){"/proc/pressure/cpu", &sources->waiting}, stalls_),
      .available = percent_((struct source){"/proc/meminfo", &sources->memory},
                            available_),
      .reclaim =
          percent_((struct source){"/proc/pressure/memory", &sources->reclaim},
                   stalls_)};
}
