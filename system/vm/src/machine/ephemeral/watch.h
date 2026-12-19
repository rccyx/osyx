#ifndef VM_MACHINE_EPHEMERAL_WATCH_H
#define VM_MACHINE_EPHEMERAL_WATCH_H

#include "machine/machine.h"

#include <libvirt/libvirt.h>

struct launch
{
  const char* name;
  // the domain XML to start
  const char* xml;
};

// starts the machine tied to this connection and waits until it powers off
// or vm gets SIGINT, SIGTERM or SIGHUP, then destroys it. MACHINE_LOST
// means libvirt went away and QEMU may still be running.
__attribute__((warn_unused_result)) struct machine_status
watch_run(virConnectPtr connection, const struct launch* launch);

#endif
