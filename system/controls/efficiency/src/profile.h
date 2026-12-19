#ifndef EFFICIENCY_PROFILE_H
#define EFFICIENCY_PROFILE_H

#include "command.h"

#include <systemd/sd-bus.h>

__attribute__((warn_unused_result)) int
efficiency_apply(sd_bus* bus, struct command* command);

// the battery service may only release a profile chosen by this command.
__attribute__((warn_unused_result)) int
efficiency_restore(sd_bus* bus, struct mode_error* error);

#endif
