#ifndef VM_MACHINE_MACHINE_H
#define VM_MACHINE_MACHINE_H

#include "arguments.h"
#include "storage/storage.h"

#include <libvirt/libvirt.h>
#include <libvirt/virterror.h>

enum machine_code
{
  MACHINE_OK = 0,
  // the name is taken by some domain, vm's or not
  MACHINE_EXISTS,
  MACHINE_MISSING,
  // the domain exists but vm didn't create it
  MACHINE_FOREIGN,
  MACHINE_RUNNING,
  MACHINE_STOPPED,
  // /dev/kvm can't be opened, the cause is in errnum
  MACHINE_NO_KVM,
  MACHINE_NO_WAYLAND,
  // the cause is in storage
  MACHINE_STORAGE,
  // the machine is gone but its files stayed, the cause is in storage
  MACHINE_FILES_KEPT,
  // the causes below are in libvirt
  MACHINE_DISK,
  MACHINE_LIBVIRT,
  // the libvirt daemon went away while an ephemeral machine ran
  MACHINE_LOST,
  // interrupts can't be routed to the ephemeral wait, the cause is in errnum
  MACHINE_SIGNALS,
  // the definition couldn't be built, the cause is in errnum
  MACHINE_DESCRIBE,
  // writing to stdout failed, the cause is in errnum
  MACHINE_OUTPUT
};

struct machine_status
{
  enum machine_code code;
  // the code's comment says which member holds the cause. codes without one
  // leave it unset.
  union
  {
    int errnum;
    struct storage_status storage;
    // copied before the next libvirt call replaces it, release it with
    // machine_release
    virError libvirt;
  } cause;
  // a cleanup that failed after the outcome above, worth a second line
  struct storage_status cleanup;
};

__attribute__((warn_unused_result)) struct machine_status
machine_connect(virConnectPtr* connection);
__attribute__((warn_unused_result)) struct machine_status
machine_create(virConnectPtr connection, const struct request* request);
// boots a persistent machine, or with --ephemeral builds one, waits until it
// powers off and wipes it.
__attribute__((warn_unused_result)) struct machine_status
machine_start(virConnectPtr connection, const struct request* request);
// presses the guest's power button. the guest decides when it's done.
__attribute__((warn_unused_result)) struct machine_status
machine_stop(virConnectPtr connection, const char* name);
// cuts the power at once, for guests that ignore the power button.
__attribute__((warn_unused_result)) struct machine_status
machine_kill(virConnectPtr connection, const char* name);
__attribute__((warn_unused_result)) struct machine_status
machine_delete(virConnectPtr connection, const char* name);
__attribute__((warn_unused_result)) struct machine_status
machine_list(virConnectPtr connection);
void machine_release(struct machine_status* status);

#endif
