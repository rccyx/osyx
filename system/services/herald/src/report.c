#include "report.h"

#include <stdio.h>
#include <string.h>
#include <unistd.h>

void report(const char* operation, int rc)
{
  if (rc < 0)
    dprintf(STDERR_FILENO, "herald: %s: %s\n", operation, strerror(-rc));
}
