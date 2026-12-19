#include "policy.h"

#include "check.h"

int main(void)
{
  struct route output = {0};
  select_route(&output, (struct selection){"speakers", 1});
  check(!changed_route(&output, 5000));
  select_route(&output, (struct selection){"headphones", 6000});
  select_route(&output, (struct selection){"speakers", 7000});
  check(!changed_route(&output, 9000));
  select_route(&output, (struct selection){"headphones", 10000});
  select_route(&output, (struct selection){"headphones", 11000});
  check(!changed_route(&output, 11499));
  check(changed_route(&output, 11500));
  select_route(&output, (struct selection){"speakers", 12000});
  check(changed_route(&output, 13500));
  select_route(&output, (struct selection){"usb interface", 14000});
  check(!changed_route(&output, 15500));
  check(!changed_route(&output, 75499));
  check(changed_route(&output, 75500));
  check(!changed_route(&output, 90000));
  select_route(&output, (struct selection){"speakers", 91000});
  select_route(&output, (struct selection){NULL, 92000});
  check(!changed_route(&output, 93000));
}
