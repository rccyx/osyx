#include "check.h"
#include "policy.h"

static void restores_once_per_charge_(void)
{
  struct battery_state state = {0};
  struct battery_reading reading = {.external = true,
                                    .mode = BATTERY_CHARGING,
                                    .percentage = 79.9};
  check(!charge_reached(&state, reading));
  reading.percentage = 80;
  check(charge_reached(&state, reading));
  // an unsuccessful restore must leave the next attempt armed.
  check(charge_reached(&state, reading));
  state.charged = true;
  reading.percentage = 100;
  check(!charge_reached(&state, reading));
  reading.external = false;
  check(!charge_reached(&state, reading));
  reading.external = true;
  check(charge_reached(&state, reading));
}

int main(void)
{
  restores_once_per_charge_();
  struct battery_state state = {0};
  check(power_update(&state, (struct transition){true, 1, 1}) == SILENT);
  check(power_update(&state, (struct transition){false, 100, 100}) == SILENT);
  check(power_update(&state, (struct transition){true, 2100, 2100}) == SILENT);
  check(power_update(&state, (struct transition){false, 3000, 3000}) == SILENT);
  check(power_update(&state, (struct transition){false, 5999, 5999}) == SILENT);
  check(power_update(&state, (struct transition){false, 6000, 6000}) == LOST);
  check(power_update(&state, (struct transition){true, 7000, 7000}) == SILENT);
  check(power_update(&state, (struct transition){true, 8000, 8000}) == ARRIVED);
  check(power_update(&state, (struct transition){true, 9000, 9000}) == SILENT);
}
