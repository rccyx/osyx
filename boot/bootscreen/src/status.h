#ifndef BOOTSCREEN_STATUS_H
#define BOOTSCREEN_STATUS_H

enum status_code
{
  STATUS_OK = 0,
  STATUS_SYSTEM,
  STATUS_EXITED,
  STATUS_KILLED,
  STATUS_USAGE,
  STATUS_THEME,
  STATUS_FONT,
  STATUS_PNG,
  STATUS_TRANSFER,
  STATUS_DENIED,
};

// errnum is the errno for STATUS_SYSTEM, the exit code for STATUS_EXITED and
// the signal for STATUS_KILLED
struct status
{
  enum status_code code;
  int errnum;
  char subject[512];
};

struct cause
{
  enum status_code code;
  const char* subject;
};

struct status status_ok(void);
struct status status_errno(const char* subject, int errnum);
struct status status_fail(struct cause cause);
void status_report(const struct status* status);

#endif
