#ifndef PRESSURE_POLICY_H
#define PRESSURE_POLICY_H
#include "changes.h"
#include "options.h"

struct counters
{
  uint64_t busy, idle;
};

enum reading_status
{
  UNAVAILABLE,
  MEASURED
};

struct reading
{
  enum reading_status status;
  double percent;
};

struct sample
{
  instant now;
  struct reading busy, waiting, available, reclaim;
};

struct episode
{
  instant since, healthy;
  bool reported;
};

struct pressure
{
  struct pressure_options limits;
  struct episode cpu, memory;
};

struct alerts
{
  bool cpu, memory;
};

__attribute__((warn_unused_result)) struct reading
utilization(struct counters previous, struct counters current);
// how much is still free at the limit, in percent
double scarce_memory(const struct pressure_options* options);
struct alerts assess(struct pressure* state, struct sample sample);
#endif
