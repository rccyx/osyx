#ifndef BATTERY_POLICY_H
#define BATTERY_POLICY_H

#include "changes.h"
#include "options.h"

enum battery_mode
{
  BATTERY_ABSENT,
  BATTERY_IDLE,
  BATTERY_CHARGING,
  BATTERY_DISCHARGING
};

struct battery_reading
{
  enum battery_mode mode;
  double percentage;
  bool external, charging;
};

struct battery_state
{
  unsigned int last_threshold;
  const struct battery_options* options;
  struct activity power;
  bool initialized, charged;
  instant since, deadline, retry;
};

// returns a borrowed title, or NULL if no alert is due
char* battery_update(struct battery_state* state,
                     struct battery_reading reading);

unsigned battery_warning(const struct battery_state* state,
                         struct battery_reading reading);
bool charge_reached(struct battery_state* state,
                    struct battery_reading reading);

enum change power_update(struct battery_state* state, struct transition event);
#endif
