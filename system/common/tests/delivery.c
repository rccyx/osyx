#include "check.h"
#include "notify.h"

#include <errno.h>
#include <sys/wait.h>

int main(void)
{
  check(setenv("DBUS_SESSION_BUS_ADDRESS", "unix:path=/dev/null/missing", 1) ==
        0);
  const struct notification notice = {.app = "usb",
                                      .body = "usb <test> & input",
                                      .tag = "fixture",
                                      .seconds = 3};
  check(send_notice(notice) == DELIVERY_FAILED);
  check(waitpid(-1, NULL, WNOHANG) == -1 && errno == ECHILD);
}
