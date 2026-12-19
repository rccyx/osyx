#ifndef SERVICES_CHANGES_H
#define SERVICES_CHANGES_H

#include <stdbool.h>
#include <stdint.h>

// absolute monotonic milliseconds. zero means no timer
typedef int64_t instant;

static inline instant earlier(instant a, instant b)
{
  return !a || (b && b < a) ? b : a;
}

enum resource
{
  POWER,
  INTERNET,
  TUNNEL,
  PERIPHERAL
};
enum change
{
  SILENT,
  ARRIVED,
  LOST,
  UNSTABLE
};

struct activity
{
  enum resource kind;
  bool up;
  bool announced, previous;
  int receipt;
  instant transitions[8];
  instant losses[3];
  instant quiet_until;
  instant failure_due;
  instant quiet_ms;
  bool unstable;
  bool correction;
};

struct transition
{
  bool up;
  instant since;
  instant now;
};

void record_change(struct activity* state, instant now);
enum change observe(struct activity* activity, struct transition event);
enum change settle(struct activity* activity, instant now);
instant pending_change(const struct activity* activity);
#endif
