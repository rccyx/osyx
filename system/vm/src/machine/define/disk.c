#include "machine/define/disk.h"

#include "machine/define/xml.h"
#include "machine/domain.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>

struct pool
{
  const struct disk* disk;
  // set on success, destroyed and freed by the caller
  virStoragePoolPtr pool;
};

// the pool only exists while the disk is created. one a crashed run left
// active is stopped first, which never touches its files.
static struct machine_status open_(virConnectPtr connection, struct pool* pool)
{
  char* name = NULL;
  if (asprintf(&name, "osyx-vm-%s", pool->disk->name) < 0)
    return (struct machine_status){.code = MACHINE_DESCRIBE,
                                   .cause.errnum = ENOMEM};
  virStoragePoolPtr stale = virStoragePoolLookupByName(connection, name);
  if (stale) {
    virStoragePoolDestroy(stale);
    virStoragePoolFree(stale);
  }
  char* xml = xml_pool(name, pool->disk->directory->text);
  const int errnum = errno;
  free(name);
  if (!xml)
    return (struct machine_status){.code = MACHINE_DESCRIBE,
                                   .cause.errnum = errnum};
  pool->pool = virStoragePoolCreateXML(connection, xml, 0);
  free(xml);
  if (!pool->pool)
    return domain_failure(MACHINE_DISK);
  return domain_outcome(MACHINE_OK);
}

struct machine_status disk_create(virConnectPtr connection,
                                  const struct disk* disk)
{
  struct pool pool = {.disk = disk};
  struct machine_status status = open_(connection, &pool);
  if (status.code != MACHINE_OK)
    return status;
  char* xml = xml_volume(disk->bytes);
  if (!xml) {
    status = (struct machine_status){.code = MACHINE_DESCRIBE,
                                     .cause.errnum = errno};
  }
  else {
    virStorageVolPtr volume = virStorageVolCreateXML(pool.pool, xml, 0);
    free(xml);
    if (volume)
      virStorageVolFree(volume);
    else
      status = domain_failure(MACHINE_DISK);
  }
  virStoragePoolDestroy(pool.pool);
  virStoragePoolFree(pool.pool);
  return status;
}
