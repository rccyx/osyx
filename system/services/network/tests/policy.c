#include "policy.h"

#include "check.h"

#include <string.h>

static struct decision sample_(struct network* n, instant now)
{
  const struct settings cfg = defaults();
  return evaluate(
      n, (struct observation){.now = now,
                              .config = &cfg,
                              .public = REACHABLE,
                              .verified_index = n->paths.via[PRIMARY]});
}

static void only_(struct decision result, const char* text)
{
  check(result.count == 1);
  check(!strcmp(result.alerts[0].body, text));
}

static void offline_startup_and_failover_(void)
{
  struct network n = {0};
  check(!sample_(&n, 1).count);
  check(!sample_(&n, 50000).count);
  n.paths.uplink = true;
  only_(sample_(&n, 60000), "internet connected");
  n.paths.uplink = false;
  check(!sample_(&n, 70000).count);
  check(!sample_(&n, 74999).count);
  n.paths.uplink = true;
  n.paths.gateway = 2;
  check(!sample_(&n, 75000).count);
  n.paths.uplink = false;
  check(!sample_(&n, 80000).count);
  only_(sample_(&n, 85000), "internet disconnected");
  check(!sample_(&n, 400000).count);
  n.paths.uplink = true;
  only_(sample_(&n, 410000), "internet restored");
}

static void combined_failure_is_one_episode_(void)
{
  struct network n = {
      .paths = {.uplink = true, .tunnels = {{"office", 7}}, .count = 1}};
  check(!sample_(&n, 1).count);
  n.paths = (struct paths){0};
  check(!sample_(&n, 1000).count);
  check(!sample_(&n, 4000).count);
  only_(sample_(&n, 6000), "internet and vpn disconnected");
  check(!sample_(&n, 16000).count);
  n.paths.uplink = true;
  only_(sample_(&n, 17000), "internet restored, vpn disconnected");
}

static void switch_and_unhinted_teardown_(void)
{
  struct network n = {.paths.uplink = true};
  check(!sample_(&n, 1).count);
  n.paths.tunnels[0] = (struct tunnel){"external", 4};
  n.paths.count = 1;
  n.paths.via[PRIMARY] = 4;
  check(!sample_(&n, 1000).count);
  only_(sample_(&n, 3000), "vpn connected");
  n.paths.count = 0;
  check(!sample_(&n, 5000).count);
  n.paths.count = 1;
  n.paths.tunnels[0].index = 5;
  n.paths.via[PRIMARY] = 5;
  check(!sample_(&n, 6000).count);
  check(!sample_(&n, 8000).count);
  n.paths.count = 0;
  check(!sample_(&n, 9000).count);
  only_(sample_(&n, 12000), "vpn disconnected");
  check(!sample_(&n, 20000).count);
}

static void wake_waits_for_the_uplink_(void)
{
  struct network n = {.paths.uplink = true};
  check(!sample_(&n, 1).count);
  n.wake = 2000;
  n.paths.uplink = false;
  check(!sample_(&n, 2000).count);
  check(!sample_(&n, 16999).count);
  only_(sample_(&n, 17000), "internet disconnected");
}

static void detects_routing_bypass_once_(void)
{
  struct network n = {.paths = {.uplink = true,
                                .tunnels = {{"office", 7}},
                                .count = 1,
                                .via = {7}}};
  check(!sample_(&n, 1).count);
  n.paths.via[PRIMARY] = 2;
  check(sample_(&n, 1000).next == 2000);
  n.paths.via[PRIMARY] = 7;
  check(!sample_(&n, 1900).count);
  n.paths.via[PRIMARY] = 2;
  check(!sample_(&n, 2000).count);
  check(!sample_(&n, 2999).count);
  check(sample_(&n, 3000).bypass);
  check(sample_(&n, 9999).bypass);
  n.paths.via[PRIMARY] = 7;
  check(!sample_(&n, 10000).bypass);
  n.paths.via[PRIMARY] = 2;
  check(!sample_(&n, 11000).bypass);
  check(sample_(&n, 12000).bypass);
  n.paths.count = 0;
  check(!sample_(&n, 13000).bypass);
}

static void distinguishes_stalls_from_tunnel_removal_(void)
{
  struct network n = {.paths = {.uplink = true,
                                .tunnels = {{"office", 7}},
                                .count = 1,
                                .via = {7}}};
  check(!sample_(&n, 1).count);
  const struct settings cfg = defaults();
  struct observation o = {.now = 20000, .config = &cfg, .public = UNREACHABLE};
  only_(evaluate(&n, o), "traffic unreachable while vpn is active");
  o.now = 90000;
  check(!evaluate(&n, o).count);
}

static void slow_replacement_has_a_fixed_deadline_(void)
{
  struct network n = {.paths = {.uplink = true,
                                .tunnels = {{"office", 7}},
                                .count = 1,
                                .via = {7}}};
  check(!sample_(&n, 1).count);
  n.paths.count = 0;
  check(!sample_(&n, 1000).count);
  n.paths.count = 1;
  n.paths.tunnels[0] = (struct tunnel){"new", 8};
  n.paths.via[PRIMARY] = 8;
  const struct settings cfg = defaults();
  struct observation o = {.now = 2000, .config = &cfg};
  check(!evaluate(&n, o).count);
  o.now = 15999;
  check(!evaluate(&n, o).count);
  o.now = 16000;
  only_(evaluate(&n, o), "vpn connection failed");
  o.now = 17000;
  check(!evaluate(&n, o).count);
  only_(sample_(&n, 20000), "vpn connected");
}

static void split_tunnel_needs_its_own_probe_(void)
{
  struct network n = {.paths.uplink = true};
  check(!sample_(&n, 1).count);
  n.paths.tunnels[0] = (struct tunnel){"split", 9};
  n.paths.count = 1;
  check(!sample_(&n, 2000).count);
  only_(sample_(&n, 4000), "vpn interface up");
  n.paths.via[PRIVATE] = 9;
  const struct settings cfg = defaults();
  struct observation o = {.now = 50000,
                          .config = &cfg,
                          .public = REACHABLE,
                          .private_result = UNREACHABLE};
  only_(evaluate(&n, o), "vpn destination unreachable");
  o.now = 70000;
  check(!evaluate(&n, o).count);
}

int main(void)
{
  slow_replacement_has_a_fixed_deadline_();
  split_tunnel_needs_its_own_probe_();
  offline_startup_and_failover_();
  combined_failure_is_one_episode_();
  switch_and_unhinted_teardown_();
  wake_waits_for_the_uplink_();
  detects_routing_bypass_once_();
  distinguishes_stalls_from_tunnel_removal_();
}
