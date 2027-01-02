#ifndef NETWORK_PROBE_H
#define NETWORK_PROBE_H
#include "changes.h"
#include "routes.h"

enum verdict
{
  WAITING,
  REACHABLE,
  UNREACHABLE
};
struct probe
{
  int fd;
  enum destination target;
  instant next;
  unsigned misses;
  enum verdict result;
  bool confirming;
};
struct result
{
  bool reached;
  instant now;
};
void probe_result(struct probe* probe, struct result result);
void probe_stop(struct probe* probe);
struct attempt
{
  const struct network_options* config;
  instant now;
  short events;
};
void probe_step(struct probe* probe, struct attempt attempt);
#endif
