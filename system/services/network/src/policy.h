#ifndef NETWORK_POLICY_H
#define NETWORK_POLICY_H
#include "probe.h"

struct vpn
{
  struct tunnel link;
  struct activity activity;
  instant appeared, missing, exposed;
  bool established, failed, bypass, stalled;
  unsigned protected;
};

struct network
{
  struct activity internet;
  struct vpn vpn[MAX_TUNNELS];
  struct paths paths;
  bool initialized, baseline, ever_online, reported_loss;
  instant wake, down, up;
};

struct observation
{
  instant now;
  const struct network_options* config;
  enum verdict public, private_result;
  unsigned verified_index;
};

struct alert
{
  struct activity* activity;
  char* body;
  const char* tag;
  bool transient;
};
struct decision
{
  struct alert alerts[MAX_TUNNELS * 2 + 1];
  size_t count;
  bool bypass;
  instant next;
};

// the way to this address goes through a VPN
bool tunneled(const struct paths* paths, enum destination target);
struct decision evaluate(struct network* state, struct observation observation);
#endif
