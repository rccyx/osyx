#ifndef SERVICES_SETTINGS_H
#define SERVICES_SETTINGS_H
#include <netinet/in.h>
#include <stdbool.h>

struct settings
{
  bool cpu, memory, input, output;
  bool connected, disconnected, vpn_connected, vpn_disconnected;
  bool power, unstable, probes, internal, hubs, success, recovery;
  unsigned interval, threshold, rearm, duration;
  unsigned levels[16];
  char primary[INET6_ADDRSTRLEN], secondary[INET6_ADDRSTRLEN],
      private_ip[INET6_ADDRSTRLEN];
  char exclude[512];
};

struct settings defaults(void);
// invalid reloads leave the running settings intact
void load_settings(const char* service, struct settings* current);
#endif
