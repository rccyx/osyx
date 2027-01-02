#ifndef NETWORK_VPN_H
#define NETWORK_VPN_H
#include "policy.h"

// one look at everything
struct cycle
{
  struct network* net;
  struct observation o;
  struct decision result;
  // the tunnel it's looking at
  struct vpn* vpn;
  bool combined;
};

// looks again at that time, unless it's over already
void schedule(struct cycle* c, instant deadline);
void raise_alert(struct cycle* c, struct alert alert);

// NULL when it's gone
const struct tunnel* find_tunnel(const struct paths* paths, const char* name);
// gives every new tunnel a slot, or the slot of the one it replaces
void discover_tunnels(struct network* n, instant now);
// the one in c->vpn
void check_tunnel(struct cycle* c);
#endif
