#ifndef VM_MACHINE_DEFINE_DISK_H
#define VM_MACHINE_DEFINE_DISK_H

#include "machine/machine.h"
#include "storage/storage.h"

#include <libvirt/libvirt.h>
#include <stdint.h>

struct disk
{
  const char* name;
  const struct path* directory;
  uint64_t bytes;
};

// creates an empty, sparse STORAGE_DISK in the directory.
__attribute__((warn_unused_result)) struct machine_status
disk_create(virConnectPtr connection, const struct disk* disk);

#endif
