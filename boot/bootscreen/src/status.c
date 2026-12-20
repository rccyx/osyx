#include "status.h"

#include <stdio.h>
#include <string.h>

static void reason_(const struct status* status, char* text, size_t size)
{
  switch (status->code) {
    case STATUS_OK:
      snprintf(text, size, "ok");
      return;
    case STATUS_SYSTEM:
      snprintf(text, size, "%s", strerror(status->errnum));
      return;
    case STATUS_EXITED:
      snprintf(text, size, "exited with %d", status->errnum);
      return;
    case STATUS_KILLED:
      snprintf(text, size, "killed by signal %d", status->errnum);
      return;
    case STATUS_USAGE:
      snprintf(text, size,
               "usage: bootscreen preview | sync | render DIRECTORY");
      return;
    case STATUS_THEME:
      snprintf(text, size, "missing or invalid value");
      return;
    case STATUS_FONT:
      snprintf(text, size, "font isn't installed");
      return;
    case STATUS_PNG:
      snprintf(text, size, "not the expected PNG");
      return;
    case STATUS_TRANSFER:
      snprintf(text, size, "check journalctl -u 'bootscreen-sync@*'");
      return;
    case STATUS_DENIED:
      snprintf(text, size, "permission denied");
      return;
  }
}

struct status status_ok(void)
{
  return (struct status){.code = STATUS_OK};
}

struct status status_errno(const char* subject, int errnum)
{
  struct status status = {.code = STATUS_SYSTEM, .errnum = errnum};
  snprintf(status.subject, sizeof status.subject, "%s", subject);
  return status;
}

struct status status_fail(struct cause cause)
{
  struct status status = {.code = cause.code};
  snprintf(status.subject, sizeof status.subject, "%s", cause.subject);
  return status;
}

void status_report(const struct status* status)
{
  char reason[256];
  reason_(status, reason, sizeof reason);
  fprintf(stderr, "bootscreen: %s: %s\n", status->subject, reason);
}
