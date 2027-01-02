#include "options.h"
#include "policy.h"
#include "session.h"
#include "temperature.h"
#include "warning.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

enum
{
  // it cools down this far before the same warning can come back
  REARM = 5,
  // a driver can show up later, and a machine without a sensor is fine too
  SEARCH_AGAIN = 60000
};

struct monitor
{
  struct session session;
  struct heat_options options;
  struct heat_state ordinary, extreme;
  struct sensors sensors;
  // the last problem in the journal, or zero once it's over
  int reported;
};

static struct heat_state watch_(struct limit limit)
{
  return (struct heat_state){.threshold = limit.above,
                             .rearm = limit.above - REARM,
                             .duration = limit.seconds};
}

// new limits start over, so something that's too hot for them says so
static void adopt_(struct monitor* m)
{
  m->ordinary = watch_(m->options.warning);
  m->extreme = watch_(m->options.critical);
}

// the seconds asleep don't count as hot or cool ones
static void resume_(struct heat_state* state)
{
  state->phase = heat_alerted(state) ? ALERTED : COOL;
}

static void complain_(struct monitor* m, int rc)
{
  if (rc == m->reported)
    return;
  m->reported = rc;
  if (rc == -ENODEV)
    dprintf(STDERR_FILENO, "heat: found no CPU temperature sensor\n");
  else
    dprintf(STDERR_FILENO, "heat: read the CPU sensor: %s\n", strerror(-rc));
}

static void warn_(struct monitor* m, struct heat_reading reading)
{
  struct session* s = &m->session;
  const bool ordinary = heat_update(&m->ordinary, reading);
  heat_update(&m->extreme, reading);
  const bool critical = heat_alerted(&m->extreme);
  if (!critical)
    warning_update(&s->warning, (struct warning_event){0});
  if (!ordinary && !critical)
    return;
  char* body = heat_message(reading.millidegrees);
  if (!body)
    perror("heat: format notification");
  else if (critical)
    warning_update(&s->warning, (struct warning_event){"heat", body, 1});
  else
    session_notify(s, (struct notification){.app = "heat",
                                            .tag = "cpu",
                                            .body = body,
                                            .seconds = 5,
                                            .urgent = true});
  free(body);
}

// returns how long to wait for the next one
static instant sample_(struct monitor* m)
{
  const bool searching = !m->sensors.count;
  int rc = searching ? temperature_open(&m->sensors, "/sys/class") : 0;
  if (rc < 0) {
    complain_(m, rc);
    // nobody can say anymore that it's still hot
    adopt_(m);
    warning_update(&m->session.warning, (struct warning_event){0});
    return SEARCH_AGAIN;
  }
  struct heat_reading reading;
  rc = temperature_read(&m->sensors, &reading.millidegrees);
  if (rc < 0) {
    complain_(m, rc);
    temperature_close(&m->sensors);
    return searching ? SEARCH_AGAIN : 1000;
  }
  m->reported = 0;
  if (clock_gettime(CLOCK_MONOTONIC, &reading.time) < 0) {
    perror("heat: read monotonic clock");
    abort();
  }
  warn_(m, reading);
  return 1000;
}

static int run_(struct monitor* m)
{
  struct session* s = &m->session;
  instant next = 0;
  adopt_(m);
  for (;;) {
    if (s->resumed) {
      resume_(&m->ordinary);
      resume_(&m->extreme);
      next = 0;
    }
    if (s->reload) {
      adopt_(m);
      next = 0;
    }
    if (!s->sleeping && monotonic_ms() >= next) {
      const instant pause = sample_(m);
      next = monotonic_ms() + pause;
    }
    const int rc =
        session_wait(s, (struct wait_set){.deadline = s->sleeping ? 0 : next});
    if (rc < 0)
      return rc;
  }
}

int main(void)
{
  struct monitor monitor = {0};
  int rc = session_open(&monitor.session, heat_section(&monitor.options));
  if (rc >= 0)
    rc = run_(&monitor);
  temperature_close(&monitor.sensors);
  return session_close(&monitor.session, rc);
}
