#ifndef VM_ARGUMENTS_H
#define VM_ARGUMENTS_H

#include <stdbool.h>
#include <stdint.h>

enum command
{
  COMMAND_CREATE,
  COMMAND_START,
  COMMAND_STOP,
  COMMAND_KILL,
  COMMAND_LIST,
  COMMAND_DELETE
};

// every field is validated, sizes are in bytes.
struct request
{
  enum command command;
  const char* name;
  const char* iso;
  unsigned cpu;
  uint64_t ram;
  uint64_t disk;
  bool ephemeral;
};

enum arguments_code
{
  ARGUMENTS_OK = 0,
  ARGUMENTS_NO_COMMAND,
  ARGUMENTS_UNKNOWN_COMMAND,
  ARGUMENTS_UNKNOWN_OPTION,
  ARGUMENTS_MISSING_VALUE,
  ARGUMENTS_REPEATED_OPTION,
  ARGUMENTS_STRAY_ARGUMENT,
  // the command needs an option that wasn't given
  ARGUMENTS_MISSING_OPTION,
  // the command doesn't take an option that was given
  ARGUMENTS_UNEXPECTED_OPTION,
  ARGUMENTS_INVALID_NAME,
  ARGUMENTS_INVALID_CPU,
  ARGUMENTS_INVALID_SIZE
};

struct arguments_status
{
  enum arguments_code code;
  // the offending argument or option, borrowed from argv or a literal
  const char* text;
};

// request is only valid when the status is ARGUMENTS_OK.
__attribute__((warn_unused_result)) struct arguments_status
arguments_parse(int argc, char** argv, struct request* request);

#endif
