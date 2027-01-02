#ifndef PRESSURE_SOURCES_H
#define PRESSURE_SOURCES_H
#include "policy.h"

// what the kernel said last time
struct sources
{
  // each file's errno, so a broken one is reported once until it recovers
  int cpu, waiting, memory, reclaim;
  // cpu usage is the difference between two looks. false makes the next one
  // the first
  struct counters previous;
  bool valid;
};

// everything but the time
struct sample read_sources(struct sources* sources);
#endif
