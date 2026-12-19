#include "bus.h"
#include "policy.h"
#include "session.h"
#include "warning.h"

#include <string.h>
#include <unistd.h>

struct watcher
{
  struct session session;
  struct backends bus;
  struct routes routes;
  struct network network;
  struct probe public, private_probe;
  unsigned verified;
  bool ready;
};

static bool private_route_(const struct paths* paths)
{
  for (size_t i = 0; i < paths->count; i++)
    if (paths->via[PRIVATE] == paths->tunnels[i].index)
      return true;
  return false;
}

static void reset_probes_(struct watcher* w)
{
  probe_stop(&w->public);
  probe_stop(&w->private_probe);
  w->verified = 0;
  const struct paths* paths = &w->network.paths;
  if (w->session.sleeping || !w->session.settings.probes || !paths->uplink)
    return;
  const instant now = monotonic_ms();
  w->public.next = now;
  // never send the private check when its route no longer selects WireGuard
  if (private_route_(paths)) {
    w->private_probe.target = PRIVATE;
    w->private_probe.next = now;
  }
}

static bool same_paths_(const struct paths* a, const struct paths* b)
{
  if (a->uplink != b->uplink || a->gateway != b->gateway ||
      a->count != b->count || memcmp(a->via, b->via, sizeof(a->via)))
    return false;
  for (size_t i = 0; i < a->count; i++)
    if (a->tunnels[i].index != b->tunnels[i].index ||
        strcmp(a->tunnels[i].name, b->tunnels[i].name))
      return false;
  return true;
}

static bool refresh_(struct watcher* w, int snapshot)
{
  if (w->session.sleeping) {
    reset_probes_(w);
    return true;
  }
  if (w->session.resumed || w->session.reload) {
    if (w->session.resumed) {
      w->network.wake = monotonic_ms();
      w->network.down = 0;
      w->network.up = 0;
    }
    w->ready = false;
  }

  if (!snapshot)
    return false;
  const bool changed =
      !w->ready || !same_paths_(&w->network.paths, &w->routes.pending);
  w->network.paths = w->routes.pending;
  w->ready = true;
  if (changed)
    reset_probes_(w);
  return changed;
}

static void check_traffic_(struct watcher* w, const struct pollfd* fds)
{
  const struct settings* cfg = &w->session.settings;
  const instant now = monotonic_ms();
  const enum destination target = w->public.target;
  const bool pending = w->public.fd >= 0;
  probe_step(&w->public, (struct attempt){cfg, now, fds[1].revents});
  if (pending && w->public.fd < 0 && !w->public.misses &&
      w->public.target == PRIMARY)
    w->verified = w->network.paths.via[target];
  if (w->public.result != REACHABLE)
    w->verified = 0;
  probe_step(&w->private_probe, (struct attempt){cfg, now, fds[2].revents});
}

static instant update_(struct watcher* w)
{
  const struct observation o = {.now = monotonic_ms(),
                                .config = &w->session.settings,
                                .public = w->public.result,
                                .private_result = w->private_probe.result,
                                .verified_index = w->verified};
  const struct decision result = evaluate(&w->network, o);
  warning_update(&w->session.warning,
                 (struct warning_event){"network",
                                        "traffic may be bypassing vpn",
                                        result.bypass ? 1U : 0U});
  for (size_t i = 0; i < result.count; i++) {
    const struct alert a = result.alerts[i];
    session_notify(&w->session,
                   (struct notification){.app = "network",
                                         .activity = a.activity,
                                         .body = a.body,
                                         .tag = a.tag,
                                         .seconds = a.transient ? 3U : 5U,
                                         .transient = a.transient});
  }
  return earlier(result.next, earlier(w->public.next, w->private_probe.next));
}

static int run_(struct watcher* w)
{
  struct pollfd fds[3] = {{.fd = w->routes.fd, .events = POLLIN}};
  for (;;) {
    session_reconcile(&w->session, &w->network.internet);
    for (size_t i = 0; i < MAX_TUNNELS; i++)
      session_reconcile(&w->session, &w->network.vpn[i].activity);
    if (w->bus.refresh) {
      w->routes.dirty = true;
      w->bus.refresh = false;
    }
    if (w->session.resumed || w->session.reload)
      w->routes.dirty = true;
    const int snapshot = routes_read(&w->routes, &w->session.settings);
    if (snapshot < 0)
      return snapshot;
    const bool reset = refresh_(w, snapshot);
    instant deadline = 0;
    if (w->ready && !w->session.sleeping && w->routes.phase == IDLE) {
      if (!reset)
        check_traffic_(w, fds);
      deadline = update_(w);
    }
    fds[1] =
        (struct pollfd){.fd = deadline ? w->public.fd : -1, .events = POLLOUT};
    fds[2] = (struct pollfd){.fd = deadline ? w->private_probe.fd : -1,
                             .events = POLLOUT};
    const int rc =
        session_wait(&w->session, (struct wait_set){fds, 3, deadline});
    if (rc < 0)
      return rc;
  }
}

int main(void)
{
  struct watcher w = {.public.fd = -1, .private_probe.fd = -1, .routes.fd = -1};
  int rc = session_open(&w.session, "network");
  w.bus.bus = w.session.bus;
  if (rc >= 0)
    rc = subscribe_backends(&w.bus);
  if (rc >= 0)
    rc = routes_open(&w.routes);
  if (rc >= 0)
    rc = run_(&w);
  if (w.routes.fd >= 0)
    close(w.routes.fd);
  probe_stop(&w.public);
  probe_stop(&w.private_probe);
  return session_close(&w.session, rc);
}
