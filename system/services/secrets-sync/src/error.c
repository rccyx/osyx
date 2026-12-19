#include "error.h"

#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

void report(const char* message)
{
  dprintf(STDERR_FILENO, "secrets-sync: %s\n", message);
}

enum failure io_failure(const char* operation)
{
  int saved = errno;
  dprintf(STDERR_FILENO, "secrets-sync: %s: %s (errno %d)\n", operation,
          strerror(saved), saved);
  errno = saved;
  return IO_FAILURE;
}

void report_exit(const char* operation, int code)
{
  dprintf(STDERR_FILENO, "secrets-sync: %s: exit status %d\n", operation, code);
}
