#include "policy.h"
#include "session.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

// report a broken kernel source once until it recovers.
struct source
{
  const char* path;
  int error;
};

static void record_(struct source* source, int error)
{
  if (error && error != source->error)
    dprintf(STDERR_FILENO, "pressure: read %s: %s\n", source->path,
            strerror(error));
  source->error = error;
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

static struct reading read_percent_(struct source* source,
                                    int (*parse)(FILE*, double*))
{
  FILE* f = fopen(source->path, "re");
  double percent = 0;
  const int rc = f ? parse(f, &percent) : -errno;
  if (f)
    fclose(f);
  record_(source, -rc);
  if (rc < 0)
    return (struct reading){.status = UNAVAILABLE};
  return (struct reading){MEASURED, percent};
}

struct report
{
  struct sample sample;
  struct alerts alerts;
};

static void report_(struct session* s, struct report report)
{
  const struct sample sample = report.sample;
  const struct alerts a = report.alerts;
  if (!a.cpu && !a.memory)
    return;
  char* body = NULL;
  const bool busy = sample.busy.status == MEASURED && sample.busy.percent >= 98;
  const char* cpu = busy ? "cpu usage" : "cpu stall time";
  const double load = busy ? sample.busy.percent : sample.waiting.percent;
  const bool low =
      sample.available.status == MEASURED && sample.available.percent <= 5;
  const char* memory = low ? "memory available" : "memory stall time";
  const double value = low ? sample.available.percent : sample.reclaim.percent;
  int length;
  if (a.cpu && a.memory)
    length = asprintf(&body, "%.0f%% %s, %.1f%% %s", load, cpu, value, memory);
  else if (a.cpu)
    length = asprintf(&body, "%.0f%% %s", load, cpu);
  else
    length = asprintf(&body, "%.1f%% %s", value, memory);
  if (length < 0) {
    perror("pressure: format notice");
    return;
  }
  session_notify(s, (struct notification){.app = "pressure",
                                          .tag = "load",
                                          .body = body,
                                          .seconds = 5});
  free(body);
}

static int run_(struct session* s)
{
  struct pressure state = {0};
  struct counters previous = {0};
  struct source cpu = {.path = "/proc/stat"},
                memory = {.path = "/proc/meminfo"};
  struct source waiting = {.path = "/proc/pressure/cpu"},
                reclaim = {.path = "/proc/pressure/memory"};
  bool valid = false;
  instant next = 0;
  for (;;) {
    const instant now = monotonic_ms();
    if (s->resumed || (next && now > next + 5000)) {
      valid = false;
      next = 0;
      state.cpu.since = state.cpu.healthy = 0;
      state.memory.since = state.memory.healthy = 0;
    }
    if (!s->sleeping && now >= next) {
      struct counters current = {0};
      FILE* f = fopen(cpu.path, "re");
      const int result = f ? counters_(f, &current) : -errno;
      if (f)
        fclose(f);
      record_(&cpu, -result);
      const struct sample sample = {
          .now = now,
          .busy = valid && !result ? utilization(previous, current)
                                   : (struct reading){.status = UNAVAILABLE},
          .waiting = read_percent_(&waiting, stalls_),
          .available = read_percent_(&memory, available_),
          .reclaim = read_percent_(&reclaim, stalls_)};
      previous = current;
      valid = !result;
      struct alerts alerts = assess(&state, sample);
      alerts.cpu = alerts.cpu && s->settings.cpu;
      alerts.memory = alerts.memory && s->settings.memory;
      report_(s, (struct report){sample, alerts});
      next = now + 5000;
    }
    const int rc =
        session_wait(s, (struct wait_set){.deadline = s->sleeping ? 0 : next});
    if (rc < 0)
      return rc;
  }
}

int main(void)
{
  struct session s;
  int rc = session_open(&s, "pressure");
  if (rc >= 0)
    rc = run_(&s);
  return session_close(&s, rc);
}
