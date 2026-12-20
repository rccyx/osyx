#ifndef BOOTSCREEN_COMMAND_H
#define BOOTSCREEN_COMMAND_H

#include "status.h"

#include <stddef.h>

struct output
{
  char text[4096];
  size_t length;
};

// argv ends with NULL, argv[0] is looked up in PATH
__attribute__((warn_unused_result)) struct status
command_run(const char* const* argv);
__attribute__((warn_unused_result)) struct status
command_capture(const char* const* argv, struct output* output);

#endif
