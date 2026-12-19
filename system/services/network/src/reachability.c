#include "probe.h"

void probe_result(struct probe* p, struct result result)
{
  const bool private_target = p->target == PRIVATE;
  if (!result.reached && p->target == PRIMARY) {
    p->target = SECONDARY;
    p->next = result.now;
    return;
  }
  if (!private_target)
    p->target = PRIMARY;
  if (result.reached) {
    p->misses = 0;
    if (p->result != REACHABLE && !p->confirming) {
      p->confirming = true;
      p->next = result.now + 2000;
      return;
    }
    p->confirming = false;
    p->result = REACHABLE;
    p->next = result.now + 10000;
    return;
  }
  p->confirming = false;
  static const instant delays[] = {2000, 3000, 5000, 10000, 15000, 30000};
  p->next = result.now + delays[p->misses];
  if (p->misses < 5)
    ++p->misses;
  if (p->misses >= 3)
    p->result = UNREACHABLE;
}
