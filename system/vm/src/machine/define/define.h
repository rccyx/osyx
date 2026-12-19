#ifndef VM_MACHINE_DEFINE_H
#define VM_MACHINE_DEFINE_H

#include "arguments.h"
#include "machine/machine.h"
#include "storage/storage.h"

#include <libvirt/libvirt.h>
#include <stdbool.h>

struct definition
{
  const struct request* request;
  // already created and empty
  struct path directory;
  bool network;
  // the domain XML, set on success and freed by the caller
  char* xml;
};

// imports the ISO and creates the disk in the directory, then describes
// the machine.
__attribute__((warn_unused_result)) struct machine_status
define_prepare(virConnectPtr connection, struct definition* definition);

#endif
