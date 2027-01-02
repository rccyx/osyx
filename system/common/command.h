#ifndef SYSTEM_COMMAND_H
#define SYSTEM_COMMAND_H

#include <stdbool.h>
#include <systemd/sd-bus.h>

enum action
{
  INVALID,
  ENABLE,
  DISABLE,
  TOGGLE,
  STATUS
};

enum
{
  USAGE_ERROR = 2
};

struct mode_error
{
  const char* operation;
  sd_bus_error bus;
  int cleanup;
};

struct command
{
  enum action action;
  struct mode_error error;
  bool active;
};

__attribute__((warn_unused_result)) enum action parse_action(int argc,
                                                             char** argv);
// prints a negative errno with what D-Bus said about it, and frees that
void report_error(struct mode_error* error, int rc);
// reports once and preserves the native status for main.
__attribute__((warn_unused_result)) int finish_command(struct command* command,
                                                       int rc);

#endif
