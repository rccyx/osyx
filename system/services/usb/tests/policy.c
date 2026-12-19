#include "check.h"
#include "devices.h"

int main(void)
{
  struct device items[] = {
      {.dock = "1-2",
       .behind_hub = true,
       .present = true,
       .activity.kind = PERIPHERAL},
      {.dock = "1-2",
       .behind_hub = true,
       .present = true,
       .activity.kind = PERIPHERAL},
      {.dock = "1-3", .present = true, .activity.kind = PERIPHERAL}};
  struct devices devices = {.items = items, .count = 3};
  detect_device(items, 1000);

  detect_device(items + 2, 1000);
  check(update_devices(&devices, 1749) == 1750);
  check(update_devices(&devices, 1750) == 2000);
  check(items[2].change == ARRIVED);
  check(items[0].change == SILENT);
  detect_device(items + 1, 1900);
  check(update_devices(&devices, 2000) == 2900);
  check(update_devices(&devices, 2900) == 0);
  check(group_devices(&devices, items) == 2);
  items[0].present = false;
  detect_device(items, 2950);
  items[0].present = true;
  detect_device(items, 3000);
  check(update_devices(&devices, 4000) == 0);
  check(items[0].change == SILENT);
}
