#include "machine/machine.h"

#include "machine/define/define.h"
#include "machine/domain.h"
#include "machine/ephemeral/ephemeral.h"

#include <stdbool.h>
#include <stdlib.h>

struct target
{
  const char* name;
  // set on success, freed by the caller with virDomainFree
  virDomainPtr domain;
  bool active;
};

static void silence_(void* opaque, virErrorPtr error)
{
  // libvirt prints every error to stderr by default, main reports once.
  (void)opaque;
  (void)error;
}

static struct machine_status storage_(struct storage_status storage)
{
  if (storage.code == STORAGE_OK)
    return domain_outcome(MACHINE_OK);
  return (struct machine_status){.code = MACHINE_STORAGE,
                                 .cause.storage = storage};
}

static struct machine_status directory_(struct definition* definition)
{
  struct storage_status status =
      storage_root(ROOT_STATE, &definition->directory);
  if (status.code == STORAGE_OK)
    status = storage_make(&definition->directory);
  if (status.code == STORAGE_OK)
    status = storage_join(&definition->directory, definition->request->name);
  if (status.code == STORAGE_OK)
    status = storage_claim(&definition->directory);
  return storage_(status);
}

static struct machine_status inspect_(virConnectPtr connection,
                                      struct target* target)
{
  struct lookup lookup = {.name = target->name};
  const struct machine_status found = domain_find(connection, &lookup);
  if (found.code != MACHINE_OK)
    return found;
  const int active = virDomainIsActive(lookup.domain);
  if (active < 0) {
    const struct machine_status failed = domain_failure(MACHINE_LIBVIRT);
    virDomainFree(lookup.domain);
    return failed;
  }
  target->domain = lookup.domain;
  target->active = active;
  return found;
}

struct machine_status machine_connect(virConnectPtr* connection)
{
  virSetErrorFunc(NULL, silence_);
  // the ephemeral wait needs the event loop registered before connecting.
  if (virEventRegisterDefaultImpl() < 0)
    return domain_failure(MACHINE_LIBVIRT);
  *connection = virConnectOpen("qemu:///session");
  if (!*connection)
    return domain_failure(MACHINE_LIBVIRT);
  return domain_outcome(MACHINE_OK);
}

struct machine_status machine_create(virConnectPtr connection,
                                     const struct request* request)
{
  struct machine_status status = domain_vacant(connection, request->name);
  struct definition definition = {.request = request, .network = true};
  if (status.code == MACHINE_OK)
    status = directory_(&definition);
  if (status.code != MACHINE_OK)
    return status;
  status = define_prepare(connection, &definition);
  if (status.code == MACHINE_OK) {
    virDomainPtr domain = virDomainDefineXML(connection, definition.xml);
    if (domain)
      virDomainFree(domain);
    else
      status = domain_failure(MACHINE_LIBVIRT);
  }
  free(definition.xml);
  if (status.code != MACHINE_OK)
    status.cleanup = storage_remove(&definition.directory);
  return status;
}

struct machine_status machine_start(virConnectPtr connection,
                                    const struct request* request)
{
  struct machine_status status = domain_kvm();
  if (status.code != MACHINE_OK)
    return status;
  if (request->ephemeral)
    return ephemeral_run(connection, request);
  struct target target = {.name = request->name};
  status = inspect_(connection, &target);
  if (status.code != MACHINE_OK)
    return status;
  if (target.active)
    status = domain_outcome(MACHINE_RUNNING);
  else if (virDomainCreate(target.domain) < 0)
    status = domain_failure(MACHINE_LIBVIRT);
  virDomainFree(target.domain);
  return status;
}

struct machine_status machine_stop(virConnectPtr connection, const char* name)
{
  struct target target = {.name = name};
  struct machine_status status = inspect_(connection, &target);
  if (status.code != MACHINE_OK)
    return status;
  if (!target.active)
    status = domain_outcome(MACHINE_STOPPED);
  else if (virDomainShutdown(target.domain) < 0)
    status = domain_failure(MACHINE_LIBVIRT);
  virDomainFree(target.domain);
  return status;
}

struct machine_status machine_kill(virConnectPtr connection, const char* name)
{
  struct target target = {.name = name};
  struct machine_status status = inspect_(connection, &target);
  if (status.code != MACHINE_OK)
    return status;
  if (!target.active)
    status = domain_outcome(MACHINE_STOPPED);
  else if (virDomainDestroy(target.domain) < 0)
    status = domain_failure(MACHINE_LIBVIRT);
  virDomainFree(target.domain);
  return status;
}

struct machine_status machine_delete(virConnectPtr connection, const char* name)
{
  struct target target = {.name = name};
  struct machine_status status = inspect_(connection, &target);
  if (status.code != MACHINE_OK)
    return status;
  if (target.active)
    status = domain_outcome(MACHINE_RUNNING);
  // libvirt deletes the firmware settings file with the definition.
  else if (virDomainUndefineFlags(target.domain, VIR_DOMAIN_UNDEFINE_NVRAM) < 0)
    status = domain_failure(MACHINE_LIBVIRT);
  virDomainFree(target.domain);
  if (status.code != MACHINE_OK)
    return status;
  struct path directory;
  struct storage_status removed = storage_root(ROOT_STATE, &directory);
  if (removed.code == STORAGE_OK)
    removed = storage_join(&directory, name);
  if (removed.code == STORAGE_OK)
    removed = storage_remove(&directory);
  if (removed.code == STORAGE_OK)
    return domain_outcome(MACHINE_OK);
  return (struct machine_status){.code = MACHINE_FILES_KEPT,
                                 .cause.storage = removed};
}

void machine_release(struct machine_status* status)
{
  if (status->code == MACHINE_DISK || status->code == MACHINE_LIBVIRT)
    virResetError(&status->cause.libvirt);
}
