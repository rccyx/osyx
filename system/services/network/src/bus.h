#ifndef NETWORK_BUS_H
#define NETWORK_BUS_H
#include <stdbool.h>
#include <systemd/sd-bus.h>

struct backends
{
  sd_bus* bus;
  bool refresh;
};
__attribute__((warn_unused_result)) int
subscribe_backends(struct backends* backends);
#endif
