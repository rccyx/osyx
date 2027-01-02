#include "policy.h"

struct reading utilization(struct counters previous, struct counters current)
{
  // a counter reset or CPU hotplug must not look like a spike
  if (current.busy < previous.busy || current.idle < previous.idle)
    return (struct reading){.status = UNAVAILABLE};
  const double busy = (double)(current.busy - previous.busy);
  const double total = busy + (double)(current.idle - previous.idle);
  if (total == 0.0)
    return (struct reading){.status = UNAVAILABLE};
  return (struct reading){MEASURED, 100 * busy / total};
}

struct condition
{
  instant now, duration;
  bool high, healthy;
};

static bool sustained_(struct episode* e, struct condition c)
{
  if (e->reported) {
    if (!c.healthy)
      e->healthy = 0;
    else if (!e->healthy)
      e->healthy = c.now;
    else if (c.now - e->healthy >= 60000)
      *e = (struct episode){0};
    return false;
  }
  if (!c.high)
    e->since = 0;
  else if (!e->since)
    e->since = c.now;
  else if (c.now - e->since >= c.duration)
    e->reported = true;
  return e->reported;
}

static bool high_(struct reading r, double limit)
{
  return r.status == MEASURED && r.percent >= limit;
}

static bool below_(struct reading r, double limit)
{
  return r.status == MEASURED && r.percent < limit;
}

double scarce_memory(const struct pressure_options* options)
{
  return 100.0 - options->memory.above;
}

struct alerts assess(struct pressure* state, struct sample s)
{
  const struct pressure_options* limits = &state->limits;
  const double busy = limits->processor.above;
  const double scarce = scarce_memory(limits);
  const struct condition cpu = {
      .now = s.now,
      .duration = (instant)limits->processor.seconds * 1000,
      .high = high_(s.busy, busy) || high_(s.waiting, 50),
      .healthy = below_(s.busy, busy - 8) && below_(s.waiting, 20)};
  const bool low =
      s.available.status == MEASURED && s.available.percent <= scarce;
  const struct condition memory = {
      .now = s.now,
      .duration = (instant)limits->memory.seconds * 1000,
      .high = low || high_(s.reclaim, 10),
      .healthy = high_(s.available, scarce * 2) && below_(s.reclaim, 2)};
  return (struct alerts){.cpu = sustained_(&state->cpu, cpu),
                         .memory = sustained_(&state->memory, memory)};
}
