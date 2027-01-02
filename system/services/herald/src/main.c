#include "herald.h"
#include "report.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <systemd/sd-daemon.h>
#include <unistd.h>

int main(void)
{
  // systemd makes both folders, herald.service says where
  const struct places places = {.state = getenv("STATE_DIRECTORY"),
                                .pictures = getenv("RUNTIME_DIRECTORY"),
                                .window = getenv("HERALD_WINDOW")};
  if (!places.state || !places.pictures || !places.window) {
    dprintf(STDERR_FILENO, "herald: needs STATE_DIRECTORY, RUNTIME_DIRECTORY "
                           "and HERALD_WINDOW\n");
    return EXIT_FAILURE;
  }
  static struct herald herald;
  int rc = herald_open(&herald, places);
  if (rc >= 0) {
    report("tell systemd it's ready", sd_notify(false, "READY=1"));
    rc = sd_event_loop(herald.event);
  }
  report(rc == -EEXIST ? "take over from another notification daemon" : "run",
         rc);
  herald_close(&herald);
  // a clean stop hands out zero, a lost bus doesn't
  return rc ? EXIT_FAILURE : EXIT_SUCCESS;
}
