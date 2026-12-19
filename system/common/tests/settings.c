#include "settings.h"

#include "check.h"

#include <sys/stat.h>

static void configure_(const char* text)
{
  FILE* f = fopen("osyx/services/network.conf", "w");
  check(f);
  check(fputs(text, f) >= 0);
  check(fclose(f) == 0);
}

int main(void)
{
  char path[] = "/tmp/osyx-settings-XXXXXX";
  check(mkdtemp(path));
  check(setenv("XDG_CONFIG_HOME", path, 1) == 0);
  check(chdir(path) == 0);
  check(mkdir("osyx", 0700) == 0);
  check(mkdir("osyx/services", 0700) == 0);
  struct settings s = defaults();
  configure_("probe_interval=25\nprobe_enabled=false\n");
  load_settings("network", &s);
  check(s.interval == 25 && !s.probes);
  configure_("probe_interval=5\nprimary=bad\n");
  load_settings("network", &s);
  check(s.interval == 25 && !s.probes);
  check(unlink("osyx/services/network.conf") == 0);
  check(rmdir("osyx/services") == 0);
  check(rmdir("osyx") == 0);
  check(chdir("/") == 0);
  check(rmdir(path) == 0);
}
