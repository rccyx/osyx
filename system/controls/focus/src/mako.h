#ifndef FOCUS_MAKO_H
#define FOCUS_MAKO_H

#include "command.h"

__attribute__((warn_unused_result)) int mako_focus(sd_bus* bus,
                                                   struct command* command);
#endif
