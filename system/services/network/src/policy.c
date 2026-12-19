#include "policy.h"

#include <string.h>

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

static const struct tunnel* find_(const struct paths* paths, const char* name)
{
  for (size_t i = 0; i < paths->count; i++)
    if (!strcmp(name, paths->tunnels[i].name))
      return &paths->tunnels[i];
  return NULL;
}

static unsigned protected_(const struct paths* paths, unsigned index)
{
  unsigned mask = 0;
  for (unsigned i = 0; i < PRIVATE; i++)
    if (paths->via[i] == index)
      mask |= 1U << i;
  return mask;
}

static void discover_(struct network* n, instant now)
{
  for (size_t i = 0; i < n->paths.count; i++) {
    const struct tunnel link = n->paths.tunnels[i];
    struct vpn* slot = NULL;
    for (size_t j = 0; j < MAX_TUNNELS; j++) {
      struct vpn* v = &n->vpn[j];
      if (!strcmp(v->link.name, link.name)) {
        slot = v;
        break;
      }
      if (!slot && !v->link.index)
        slot = v;
    }
    if (slot && slot->link.index)
      continue;
    // a switch can change both the kernel index and the interface name
    for (size_t j = 0; j < MAX_TUNNELS; j++) {
      struct vpn* v = &n->vpn[j];
      if (v->established && !find_(&n->paths, v->link.name) &&
          (!v->missing || now - v->missing <= 3000))
      {
        if (!v->missing)
          v->missing = now;
        v->link = link;
        v->established = false;
        v->appeared = now;
        v->protected = 0;
        v->exposed = 0;
        slot = NULL;
        break;
      }
    }
    if (!slot)
      continue;
    *slot = (struct vpn){.link = link,
                         .appeared = now,
                         .established = !n->initialized,
                         .activity = {.kind = TUNNEL,
                                      .up = !n->initialized,
                                      .announced = !n->initialized}};
  }
}

struct cycle
{
  struct network* net;
  struct observation o;
  struct decision result;
  bool combined;
};

static void schedule_(struct cycle* c, instant deadline)
{
  if (deadline > c->o.now)
    c->result.next = earlier(c->result.next, deadline);
}

static bool bypass_(struct vpn* v, const struct paths* paths)
{
  const unsigned current = protected_(paths, v->link.index);
  v->protected |= current;
  for (unsigned i = 0; i < PRIVATE; i++) {
    if (!(v->protected & (1U << i)) || !paths->via[i] || (current & (1U << i)))
      continue;
    bool tunneled = false;
    for (size_t j = 0; j < paths->count; j++)
      if (paths->via[i] == paths->tunnels[j].index)
        tunneled = true;
    if (!tunneled)
      return true;
  }
  return false;
}

static void vpn_notice_(struct cycle* c, struct vpn* v, enum change change)
{
  const struct settings* cfg = c->o.config;
  const bool lost = change == LOST;
  if (change == SILENT || !(lost ? cfg->vpn_disconnected : cfg->vpn_connected))
    return;
  if (!c->net->internet.up && lost) {
    c->combined = true;
    return;
  }
  const bool verified = c->o.verified_index == v->link.index ||
                        (c->net->paths.via[PRIVATE] == v->link.index &&
                         c->o.private_result == REACHABLE);
  c->result.alerts[c->result.count++] =
      (struct alert){.activity = &v->activity,
                     .body = lost       ? "vpn disconnected"
                             : verified ? "vpn connected"
                                        : "vpn interface up",
                     .tag = v->link.name,
                     .transient = !lost};
}

static void missing_(struct cycle* c, struct vpn* v)
{
  const instant now = c->o.now;
  if (!v->missing)
    v->missing = now;
  if (!v->established && !v->activity.up)
    return;
  instant due = v->missing + 3000;
  if (c->net->down && c->net->internet.up)
    due = c->net->down + 5000 > due ? c->net->down + 5000 : due;
  if (c->net->wake)
    due = c->net->wake + (c->net->paths.uplink ? 25000 : 15000);
  if (due > now) {
    schedule_(c, due);
    return;
  }
  v->established = false;
  vpn_notice_(
      c, v, observe(&v->activity, (struct transition){false, v->missing, now}));
}

static void establish_(struct cycle* c, struct vpn* v)
{
  const struct observation o = c->o;
  const struct paths* paths = &c->net->paths;
  const bool private_target = paths->via[PRIVATE] == v->link.index;
  const bool test = o.config->probes && (v->protected || private_target);
  const bool verified = o.verified_index == v->link.index ||
                        (private_target && o.private_result == REACHABLE);
  const instant timeout =
      v->activity.up && v->missing ? v->missing + 15000 : v->appeared + 20000;
  if (o.now < v->appeared + 2000 || (test && !verified)) {
    schedule_(c, v->appeared + 2000);
    schedule_(c, timeout);
    if (o.now >= timeout && !v->failed && c->net->internet.up) {
      v->activity.up = false;
      v->activity.announced = false;
      v->failed = true;
      if (o.config->vpn_disconnected)
        c->result.alerts[c->result.count++] =
            (struct alert){.body = "vpn connection failed",
                           .tag = v->link.name};
    }
    return;
  }
  v->established = true;
  v->missing = 0;
  const enum change change =
      observe(&v->activity, (struct transition){true, v->appeared, o.now});
  vpn_notice_(c, v, change);
  v->failed = false;
}

static void check_private_(struct cycle* c, struct vpn* v)
{
  const struct paths* paths = &c->net->paths;
  if (paths->via[PRIVATE] != v->link.index || !c->net->internet.up || v->bypass)
    return;
  if (c->o.private_result == UNREACHABLE && !v->stalled) {
    v->stalled = true;
    if (c->o.config->vpn_disconnected)
      c->result.alerts[c->result.count++] =
          (struct alert){.body = "vpn destination unreachable",
                         .tag = v->link.name};
  }
  else if (v->stalled && c->o.private_result == REACHABLE) {
    v->stalled = false;
    if (c->o.config->vpn_connected)
      c->result.alerts[c->result.count++] =
          (struct alert){.body = "vpn connectivity restored",
                         .tag = v->link.name,
                         .transient = true};
  }
}

static void tunnel_(struct cycle* c, struct vpn* v)
{
  const struct paths* paths = &c->net->paths;
  const struct tunnel* link = find_(paths, v->link.name);
  if (!link) {
    v->exposed = 0;
    v->bypass = false;
    missing_(c, v);
    if (!v->established)
      vpn_notice_(c, v, settle(&v->activity, c->o.now));
    if (!v->established && c->o.now >= v->missing + 310000)
      *v = (struct vpn){0};
  }
  else {
    if (link->index != v->link.index || v->missing > v->appeared) {
      if (!v->missing && v->activity.up)
        v->missing = c->o.now;
      v->failed = false;
      v->link = *link;
      v->appeared = c->o.now;
      v->established = false;
      v->protected = 0;
      v->exposed = 0;
    }
    const bool exposed = paths->uplink && bypass_(v, paths) &&
                         (!c->net->wake || c->o.now >= c->net->wake + 25000);
    // wg-quick can remove policy rules before deleting the interface
    if (!exposed)
      v->exposed = 0;
    else if (!v->exposed)
      v->exposed = c->o.now;
    if (exposed)
      schedule_(c, v->exposed + 1000);
    const bool bypass = exposed && c->o.now >= v->exposed + 1000;
    if (bypass)
      c->result.bypass = true;
    v->bypass = bypass;
    if (!v->established)
      establish_(c, v);
    else {
      check_private_(c, v);
      vpn_notice_(c, v, settle(&v->activity, c->o.now));
    }
  }
  schedule_(c, pending_change(&v->activity));
}

static char* internet_text_(struct cycle* c, enum change change)
{
  struct network* n = c->net;
  if (change == ARRIVED) {
    if (n->reported_loss)
      return "internet restored, vpn disconnected";
    return n->ever_online ? "internet restored" : "internet connected";
  }
  if (change == UNSTABLE && c->o.config->unstable)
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
  discover_(n, o.now);
  const enum change change = internet_(n, o);
  if (n->wake) {
    schedule_(&c, n->wake + 15000);
    schedule_(&c, n->wake + 25000);
  }
  if (n->down && n->internet.up)
    schedule_(&c, n->down + 5000);
  if (n->up && !n->internet.up && !o.config->probes)
    schedule_(&c, n->up + 2000);
  schedule_(&c, pending_change(&n->internet));
  for (size_t i = 0; i < MAX_TUNNELS; i++)
    if (n->vpn[i].link.index)
      tunnel_(&c, &n->vpn[i]);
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
          !find_(&n->paths, n->vpn[i].link.name))
      {
        c.combined = true;
        n->reported_loss = true;
      }
  if (change != SILENT &&
      (restored ? o.config->connected : o.config->disconnected))
    c.result.alerts[c.result.count++] =
        (struct alert){.activity = &n->internet,
                       .body = internet_text_(&c, change),
                       .tag = "internet",
                       .transient = restored};
  if (restored)
    n->ever_online = true;
  if (n->wake && o.now >= n->wake + 25000)
    n->wake = 0;
  return c.result;
}
