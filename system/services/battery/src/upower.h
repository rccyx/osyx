#ifndef BATTERY_UPOWER_H
#define BATTERY_UPOWER_H

#include "policy.h"

#include <stdbool.h>
#include <systemd/sd-bus.h>

// sd-bus returns negative errno on failure
__attribute__((warn_unused_result)) int
upower_read(sd_bus* bus, struct battery_reading* reading);

__attribute__((warn_unused_result)) int upower_subscribe(sd_bus* bus,
                                                         bool* changed);

#endif
