#ifndef VM_MACHINE_EPHEMERAL_EPHEMERAL_H
#define VM_MACHINE_EPHEMERAL_EPHEMERAL_H

#include "arguments.h"
#include "machine/machine.h"

#include <libvirt/libvirt.h>

// builds a throwaway machine, waits until it powers off or vm is
// interrupted, then wipes it.
__attribute__((warn_unused_result)) struct machine_status
ephemeral_run(virConnectPtr connection, const struct request* request);

#endif
