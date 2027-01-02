#include "policy.h"

#include "vpn.h"

static enum change internet_(struct network* n, struct observation o)
{
  const bool available = n->paths.uplink;
  const bool failed = o.public == UNREACHABLE;
  const bool ok = available && (o.public == REACHABLE || !o.config->probes);
  if (!available || failed) {
    n->up = 0;
    if (!n->down)
      n->down = o.now;
  }
  else if (ok || n->internet.up) {
    n->down = 0;
    if (!n->up)
      n->up = o.now;
  }
  if (n->wake && o.now < n->wake + 15000 && !ok)
    return SILENT;
  if (!n->initialized) {
    n->initialized = true;
    n->baseline = available;
    n->internet.kind = INTERNET;
  }
  if (n->baseline && (ok || !available || failed)) {
    n->baseline = false;
    n->internet.up = ok;
    n->internet.announced = ok;
    n->ever_online = ok;
    return SILENT;
  }
  if (n->internet.up && n->down &&
      (failed || o.now >= n->down + 5000 || n->wake))
    return observe(&n->internet, (struct transition){false, n->down, o.now});
  if (!n->internet.up && ok && (o.config->probes || o.now >= n->up + 2000))
    return observe(&n->internet, (struct transition){true, n->up, o.now});
  return settle(&n->internet, o.now);
}

static char* internet_text_(struct cycle* c, enum change change)
{
  struct network* n = c->net;
  if (change == ARRIVED) {
    if (n->reported_loss)
      return "internet restored, vpn disconnected";
    return n->ever_online ? "internet restored" : "internet connected";
  }
  if (change == UNSTABLE)
    return "internet disconnected, connection unstable";
  if (c->combined)
    return "internet and vpn disconnected";
  if (!n->paths.uplink)
    return "internet disconnected";
  return n->paths.count ? "traffic unreachable while vpn is active"
                        : "internet unreachable";
}

struct decision evaluate(struct network* n, struct observation o)
{
  struct cycle c = {.net = n, .o = o};
  discover_tunnels(n, o.now);
  const enum change change = internet_(n, o);
  if (n->wake) {
    schedule(&c, n->wake + 15000);
    schedule(&c, n->wake + 25000);
  }
  if (n->down && n->internet.up)
    schedule(&c, n->down + 5000);
  if (n->up && !n->internet.up && !o.config->probes)
    schedule(&c, n->up + 2000);
  schedule(&c, pending_change(&n->internet));
  for (size_t i = 0; i < MAX_TUNNELS; i++) {
    c.vpn = &n->vpn[i];
    if (c.vpn->link.index)
      check_tunnel(&c);
  }
  if (c.combined)
    n->reported_loss = true;
  if (n->paths.count)
    n->reported_loss = false;
  const bool restored = change == ARRIVED;
  // a tunnel can disappear after the uplink, while its loss timer is still
  // running
  if (change == LOST && !n->paths.uplink)
    for (size_t i = 0; i < MAX_TUNNELS; i++)
      if (n->vpn[i].missing && n->vpn[i].activity.up &&
          !find_tunnel(&n->paths, n->vpn[i].link.name))
      {
        c.combined = true;
        n->reported_loss = true;
      }
  if (change != SILENT && o.config->internet)
    raise_alert(&c, (struct alert){.activity = &n->internet,
                                   .body = internet_text_(&c, change),
                                   .tag = "internet",
                                   .transient = restored});
  if (restored)
    n->ever_online = true;
  if (n->wake && o.now >= n->wake + 25000)
    n->wake = 0;
  return c.result;
}
