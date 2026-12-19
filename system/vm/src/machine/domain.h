#ifndef VM_MACHINE_DOMAIN_H
#define VM_MACHINE_DOMAIN_H

#include "machine/machine.h"

#include <libvirt/libvirt.h>
#include <stdbool.h>

// marks domains vm created, so it never touches anyone else's.
#define DOMAIN_NAMESPACE "urn:osyx:vm"

struct lookup
{
  const char* name;
  // set on success, freed by the caller with virDomainFree
  virDomainPtr domain;
};

// libvirt's last error becomes the cause, so call it right after the
// failed libvirt call.
__attribute__((warn_unused_result)) struct machine_status
domain_failure(enum machine_code code);
// an outcome with no cause underneath: success, or a refusal like a
// machine that's already running.
__attribute__((warn_unused_result)) struct machine_status
domain_outcome(enum machine_code code);

// OK when no domain at all uses the name, so vm never shadows one made
// elsewhere.
__attribute__((warn_unused_result)) struct machine_status
domain_vacant(virConnectPtr connection, const char* name);
// finds a domain vm created and refuses anything else.
__attribute__((warn_unused_result)) struct machine_status
domain_find(virConnectPtr connection, struct lookup* lookup);
// owned is only set on success. no metadata means vm didn't create it.
__attribute__((warn_unused_result)) struct machine_status
domain_owned(virDomainPtr domain, bool* owned);
__attribute__((warn_unused_result)) struct machine_status domain_kvm(void);

#endif
