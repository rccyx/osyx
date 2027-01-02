#include "vpn.h"

#include <string.h>

const struct tunnel* find_tunnel(const struct paths* paths, const char* name)
{
  for (size_t i = 0; i < paths->count; i++)
    if (!strcmp(name, paths->tunnels[i].name))
      return &paths->tunnels[i];
  return NULL;
}

bool tunneled(const struct paths* paths, enum destination target)
{
  for (size_t i = 0; i < paths->count; i++)
    if (paths->via[target] == paths->tunnels[i].index)
      return true;
  return false;
}

static unsigned protected_(const struct paths* paths, unsigned index)
{
  unsigned mask = 0;
  for (unsigned i = 0; i < PRIVATE; i++)
    if (paths->via[i] == index)
      mask |= 1U << i;
  return mask;
}

struct arrival
{
  struct tunnel link;
  instant now;
};

static void restart_(struct vpn* v, struct arrival arrival)
{
  v->link = arrival.link;
  v->appeared = arrival.now;
  v->established = false;
  v->failed = false;
  v->protected = 0;
  v->exposed = 0;
}

// the one with this name, or a free one, or NULL
static struct vpn* slot_(struct network* n, const char* name)
{
  struct vpn* unused = NULL;
  for (size_t i = 0; i < MAX_TUNNELS; i++) {
    struct vpn* v = &n->vpn[i];
    if (!strcmp(v->link.name, name))
      return v;
    if (!unused && !v->link.index)
      unused = v;
  }
  return unused;
}

// the tunnel that just went away, or NULL
static struct vpn* replaced_(struct network* n, instant now)
{
  for (size_t i = 0; i < MAX_TUNNELS; i++) {
    struct vpn* v = &n->vpn[i];
    if (v->established && !find_tunnel(&n->paths, v->link.name) &&
        (!v->missing || now - v->missing <= 3000))
      return v;
  }
  return NULL;
}

void discover_tunnels(struct network* n, instant now)
{
  for (size_t i = 0; i < n->paths.count; i++) {
    const struct arrival arrival = {n->paths.tunnels[i], now};
    struct vpn* slot = slot_(n, arrival.link.name);
    if (slot && slot->link.index)
      continue;
    // a switch can change both the kernel index and the interface name
    struct vpn* old = replaced_(n, now);
    if (old) {
      if (!old->missing)
        old->missing = now;
      restart_(old, arrival);
    }
    else if (slot) {
      *slot = (struct vpn){.link = arrival.link,
                           .appeared = now,
                           .established = !n->initialized,
                           .activity = {.kind = TUNNEL,
                                        .up = !n->initialized,
                                        .announced = !n->initialized}};
    }
  }
}

void schedule(struct cycle* c, instant deadline)
{
  if (deadline > c->o.now)
    c->result.next = earlier(c->result.next, deadline);
}

void raise_alert(struct cycle* c, struct alert alert)
{
  c->result.alerts[c->result.count++] = alert;
}

static bool verified_(const struct cycle* c)
{
  const unsigned index = c->vpn->link.index;
  return c->o.verified_index == index || (c->net->paths.via[PRIVATE] == index &&
                                          c->o.private_result == REACHABLE);
}

static bool bypassed_(struct vpn* v, const struct paths* paths)
{
  const unsigned current = protected_(paths, v->link.index);
  v->protected |= current;
  for (unsigned i = 0; i < PRIVATE; i++) {
    const bool lost = v->protected & ~current & (1U << i);
    if (lost && paths->via[i] && !tunneled(paths, i))
      return true;
  }
  return false;
}

static void announce_(struct cycle* c, enum change change)
{
  const bool lost = change == LOST;
  if (change == SILENT || !c->o.config->vpn)
    return;
  if (!c->net->internet.up && lost) {
    c->combined = true;
    return;
  }
  raise_alert(c, (struct alert){.activity = &c->vpn->activity,
                                .body = lost           ? "disconnected"
                                        : verified_(c) ? "connected"
                                                       : "interface up",
                                .tag = c->vpn->link.name,
                                .transient = !lost});
}

static void missing_(struct cycle* c)
{
  const struct network* n = c->net;
  struct vpn* v = c->vpn;
  const instant now = c->o.now;
  if (!v->missing)
    v->missing = now;
  if (!v->established && !v->activity.up)
    return;
  instant due = v->missing + 3000;
  if (n->down && n->internet.up && n->down + 5000 > due)
    due = n->down + 5000;
  if (n->wake)
    due = n->wake + (n->paths.uplink ? 25000 : 15000);
  if (due > now) {
    schedule(c, due);
    return;
  }
  v->established = false;
  announce_(c,
            observe(&v->activity, (struct transition){false, v->missing, now}));
}

static void establish_(struct cycle* c)
{
  struct vpn* v = c->vpn;
  const instant now = c->o.now;
  const bool testable =
      v->protected || c->net->paths.via[PRIVATE] == v->link.index;
  const bool waiting = c->o.config->probes && testable && !verified_(c);
  if (now >= v->appeared + 2000 && !waiting) {
    v->established = true;
    v->missing = 0;
    announce_(
        c, observe(&v->activity, (struct transition){true, v->appeared, now}));
    v->failed = false;
    return;
  }
  const instant timeout =
      v->activity.up && v->missing ? v->missing + 15000 : v->appeared + 20000;
  schedule(c, v->appeared + 2000);
  schedule(c, timeout);
  if (now < timeout || v->failed || !c->net->internet.up)
    return;
  v->activity.up = false;
  v->activity.announced = false;
  v->failed = true;
  if (c->o.config->vpn)
    raise_alert(
        c, (struct alert){.body = "connection failed", .tag = v->link.name});
}

static void check_private_(struct cycle* c)
{
  struct vpn* v = c->vpn;
  if (c->net->paths.via[PRIVATE] != v->link.index || !c->net->internet.up ||
      v->bypass)
    return;
  if (c->o.private_result == UNREACHABLE && !v->stalled) {
    v->stalled = true;
    if (c->o.config->vpn)
      raise_alert(c, (struct alert){.body = "destination unreachable",
                                    .tag = v->link.name});
  }
  else if (v->stalled && c->o.private_result == REACHABLE) {
    v->stalled = false;
    if (c->o.config->vpn)
      raise_alert(c, (struct alert){.body = "connectivity restored",
                                    .tag = v->link.name,
                                    .transient = true});
  }
}

static void present_(struct cycle* c, const struct tunnel* link)
{
  const struct network* n = c->net;
  struct vpn* v = c->vpn;
  const instant now = c->o.now;
  if (link->index != v->link.index || v->missing > v->appeared) {
    if (!v->missing && v->activity.up)
      v->missing = now;
    restart_(v, (struct arrival){*link, now});
  }
  const bool exposed = n->paths.uplink && bypassed_(v, &n->paths) &&
                       (!n->wake || now >= n->wake + 25000);
  // wg-quick can remove policy rules before deleting the interface
  if (!exposed)
    v->exposed = 0;
  else if (!v->exposed)
    v->exposed = now;
  if (exposed)
    schedule(c, v->exposed + 1000);
  v->bypass = exposed && now >= v->exposed + 1000;
  c->result.bypass = c->result.bypass || v->bypass;
  if (!v->established) {
    establish_(c);
    return;
  }
  check_private_(c);
  announce_(c, settle(&v->activity, now));
}

static void absent_(struct cycle* c)
{
  struct vpn* v = c->vpn;
  v->exposed = 0;
  v->bypass = false;
  missing_(c);
  if (v->established)
    return;
  announce_(c, settle(&v->activity, c->o.now));
  if (c->o.now >= v->missing + 310000)
    *v = (struct vpn){0};
}

void check_tunnel(struct cycle* c)
{
  const struct tunnel* link = find_tunnel(&c->net->paths, c->vpn->link.name);
  if (link)
    present_(c, link);
  else
    absent_(c);
  schedule(c, pending_change(&c->vpn->activity));
}
