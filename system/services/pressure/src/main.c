#include "options.h"
#include "policy.h"
#include "session.h"
#include "sources.h"

#include <stdio.h>
#include <stdlib.h>

struct monitor
{
  struct session session;
  struct pressure_options options;
};

struct report
{
  struct sample sample;
  struct alerts alerts;
};

struct load
{
  char* app;
  double percent;
  const char* state;
};

static void send_(struct session* session, struct load load)
{
  char* body = NULL;
  if (asprintf(&body, "%.1f%% %s", load.percent, load.state) < 0) {
    perror("pressure: format notice");
    return;
  }
  session_notify(session, (struct notification){.app = load.app,
                                                .tag = "load",
                                                .body = body,
                                                .seconds = 5});
  free(body);
}

static struct load processor_(const struct monitor* m, struct sample sample)
{
  const bool busy = sample.busy.status == MEASURED &&
                    sample.busy.percent >= m->options.processor.above;
  return busy ? (struct load){"cpu", sample.busy.percent, "usage"}
              : (struct load){"cpu", sample.waiting.percent, "stall time"};
}

static struct load memory_(const struct monitor* m, struct sample sample)
{
  const bool low = sample.available.status == MEASURED &&
                   sample.available.percent <= scarce_memory(&m->options);
  return low ? (struct load){"memory", sample.available.percent, "available"}
             : (struct load){"memory", sample.reclaim.percent, "stall time"};
}

static void report_(struct monitor* m, struct report report)
{
  if (report.alerts.cpu)
    send_(&m->session, processor_(m, report.sample));
  if (report.alerts.memory)
    send_(&m->session, memory_(m, report.sample));
}

static int run_(struct monitor* m)
{
  struct session* s = &m->session;
  struct pressure state = {.limits = m->options};
  struct sources sources = {0};
  instant next = 0;
  for (;;) {
    const instant now = monotonic_ms();
    if (s->reload)
      state = (struct pressure){.limits = m->options};
    if (s->resumed || (next && now > next + 5000)) {
      sources.valid = false;
      next = 0;
      state.cpu.since = state.cpu.healthy = 0;
      state.memory.since = state.memory.healthy = 0;
    }
    if (!s->sleeping && now >= next) {
      struct sample sample = read_sources(&sources);
      sample.now = now;
      report_(m, (struct report){sample, assess(&state, sample)});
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
  struct monitor monitor;
  int rc = session_open(&monitor.session, pressure_section(&monitor.options));
  if (rc >= 0)
    rc = run_(&monitor);
  return session_close(&monitor.session, rc);
}
