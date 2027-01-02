#ifndef HEAT_POLICY_H
#define HEAT_POLICY_H

#include <stdbool.h>
#include <time.h>

struct heat_reading
{
  struct timespec time;
  int millidegrees;
};

struct heat_state
{
  enum
  {
    COOL,
    HEATING,
    ALERTED,
    COOLING
  } phase;
  struct timespec deadline;
  unsigned threshold, rearm, duration;
};

// it warned, and it hasn't been cool for long enough since
bool heat_alerted(const struct heat_state* state);
// true when it has to warn
bool heat_update(struct heat_state* state, struct heat_reading reading);

// caller frees the message
__attribute__((warn_unused_result)) char* heat_message(int millidegrees);

#endif
