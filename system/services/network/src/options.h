#ifndef NETWORK_OPTIONS_H
#define NETWORK_OPTIONS_H
#include "settings.h"

#include <netinet/in.h>

struct network_options
{
  // which of the two gets a card when it comes and goes
  bool internet, vpn;
  // checking that the internet really answers, and the seconds between checks
  bool probes;
  unsigned check_every;
  // where to check, and the routes to them say if a VPN is in use
  char primary[INET6_ADDRSTRLEN], secondary[INET6_ADDRSTRLEN];
  // an address only the VPN can reach, or empty
  char vpn_address[INET6_ADDRSTRLEN];
};

extern const struct network_options NETWORK_DEFAULTS;
struct section network_section(struct network_options* values);
#endif
