#include "machine/domain.h"

#include <errno.h>
#include <stdlib.h>
#include <unistd.h>

struct machine_status domain_failure(enum machine_code code)
{
  // virCopyLastError resets the target first, so it has to start zeroed.
  struct machine_status status = {.code = code, .cause.libvirt = {0}};
  virCopyLastError(&status.cause.libvirt);
  return status;
}

struct machine_status domain_outcome(enum machine_code code)
{
  return (struct machine_status){.code = code};
}

struct machine_status domain_vacant(virConnectPtr connection, const char* name)
{
  virDomainPtr domain = virDomainLookupByName(connection, name);
  if (domain) {
    virDomainFree(domain);
    return domain_outcome(MACHINE_EXISTS);
  }
  if (virGetLastErrorCode() == VIR_ERR_NO_DOMAIN)
    return domain_outcome(MACHINE_OK);
  return domain_failure(MACHINE_LIBVIRT);
}

struct machine_status domain_find(virConnectPtr connection,
                                  struct lookup* lookup)
{
  virDomainPtr domain = virDomainLookupByName(connection, lookup->name);
  if (!domain && virGetLastErrorCode() == VIR_ERR_NO_DOMAIN)
    return domain_outcome(MACHINE_MISSING);
  if (!domain)
    return domain_failure(MACHINE_LIBVIRT);
  bool owned = false;
  struct machine_status status = domain_owned(domain, &owned);
  if (status.code == MACHINE_OK && !owned)
    status = domain_outcome(MACHINE_FOREIGN);
  if (status.code != MACHINE_OK) {
    virDomainFree(domain);
    return status;
  }
  lookup->domain = domain;
  return status;
}

struct machine_status domain_owned(virDomainPtr domain, bool* owned)
{
  char* metadata = virDomainGetMetadata(domain, VIR_DOMAIN_METADATA_ELEMENT,
                                        DOMAIN_NAMESPACE, 0);
  if (!metadata && virGetLastErrorCode() != VIR_ERR_NO_DOMAIN_METADATA)
    return domain_failure(MACHINE_LIBVIRT);
  *owned = metadata != NULL;
  free(metadata);
  return domain_outcome(MACHINE_OK);
}

struct machine_status domain_kvm(void)
{
  if (!access("/dev/kvm", R_OK | W_OK))
    return domain_outcome(MACHINE_OK);
  return (struct machine_status){.code = MACHINE_NO_KVM, .cause.errnum = errno};
}
