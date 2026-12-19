#include "changes.h"

#include "check.h"

static void burst_ends_with_one_correction_(void)
{
  struct activity vpn = {.kind = TUNNEL, .up = true, .announced = true};
  check(observe(&vpn, (struct transition){false, 1000, 4000}) == LOST);
  check(observe(&vpn, (struct transition){true, 6000, 8000}) == ARRIVED);
  check(observe(&vpn, (struct transition){false, 11000, 14000}) == SILENT);
  check(observe(&vpn, (struct transition){false, 30000, 40999}) == SILENT);
  check(settle(&vpn, 41000) == LOST);
  check(settle(&vpn, 74000) == SILENT);
}

static void quiet_period_extends_until_stable_(void)
{
  struct activity usb = {.kind = PERIPHERAL};
  for (int i = 1; i <= 9; i++) {
    const enum change c =
        observe(&usb, (struct transition){i % 2 != 0, i * 4000, i * 4000});
    check(c == (i == 1 ? ARRIVED : i == 2 ? LOST : SILENT));
  }
  check(settle(&usb, 335999) == SILENT);
  check(settle(&usb, 336000) == ARRIVED);
  check(settle(&usb, 400000) == SILENT);
}

static void reports_instability_once_(void)
{
  struct activity power = {.kind = POWER, .up = true, .announced = true};
  for (int i = 1; i <= 7; i++) {
    const enum change c =
        observe(&power, (struct transition){i % 2 == 0, i * 5000, i * 5000});
    check((c == UNSTABLE) == (i == 5));
  }
  check(settle(&power, 200000) == SILENT);
}

int main(void)
{
  burst_ends_with_one_correction_();
  quiet_period_extends_until_stable_();
  reports_instability_once_();
}
