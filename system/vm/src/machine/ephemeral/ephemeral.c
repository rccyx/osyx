#include "machine/ephemeral/ephemeral.h"

#include "machine/define/define.h"
#include "machine/domain.h"
#include "machine/ephemeral/watch.h"
#include "storage/storage.h"

#include <stdbool.h>
#include <stdlib.h>
#include <unistd.h>

static struct machine_status held_(struct storage_status status)
{
  if (status.code == STORAGE_LEFTOVER)
    return domain_outcome(MACHINE_RUNNING);
  return (struct machine_status){.code = MACHINE_STORAGE,
                                 .cause.storage = status};
}

struct machine_status ephemeral_run(virConnectPtr connection,
                                    const struct request* request)
{
  struct machine_status status = domain_vacant(connection, request->name);
  if (status.code != MACHINE_OK)
    return status;
  struct hold hold = {.name = request->name};
  const struct storage_status held = storage_hold(&hold);
  if (held.code != STORAGE_OK) {
    if (hold.fd >= 0)
      close(hold.fd);
    return held_(held);
  }
  struct definition definition = {.request = request,
                                  .directory = hold.directory};
  status = define_prepare(connection, &definition);
  if (status.code == MACHINE_OK)
    status = watch_run(connection, &(struct launch){.name = request->name,
                                                    .xml = definition.xml});
  free(definition.xml);
  // a lost connection can leave QEMU running, so its files stay put until
  // the next run finds them unlocked.
  const bool lost = status.code == MACHINE_LOST;
  const struct storage_status removed =
      lost ? (struct storage_status){.code = STORAGE_OK}
           : storage_remove(&hold.directory);
  close(hold.fd);
  if (status.code == MACHINE_OK && removed.code != STORAGE_OK)
    return (struct machine_status){.code = MACHINE_FILES_KEPT,
                                   .cause.storage = removed,
                                   .cleanup = hold.reaped};
  status.cleanup = removed.code != STORAGE_OK ? removed : hold.reaped;
  return status;
}
