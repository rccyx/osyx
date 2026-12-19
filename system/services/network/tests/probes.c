#include "check.h"
#include "probe.h"

int main(void)
{
  struct probe probe = {.fd = -1, .result = REACHABLE};
  for (int round = 1; round <= 3; round++) {
    const instant now = round * 10000;
    probe_result(&probe, (struct result){false, now});
    check(probe.target == SECONDARY && probe.result == REACHABLE);
    probe_result(&probe, (struct result){false, now + 1});
    check(probe.result == (round == 3 ? UNREACHABLE : REACHABLE));
  }
  check(probe.next == 35001);
  probe_result(&probe, (struct result){true, 36000});
  check(probe.result == UNREACHABLE && probe.next == 38000);
  probe_result(&probe, (struct result){true, 38000});
  check(probe.result == REACHABLE);
  probe_stop(&probe);
  check(!probe.next && probe.result == WAITING);
}
