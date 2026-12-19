#include "machine/define/define.h"

#include "machine/define/disk.h"
#include "machine/define/xml.h"
#include "machine/domain.h"

#include <errno.h>
#include <stdlib.h>

static struct machine_status display_(struct display* display)
{
  display->wayland = getenv("WAYLAND_DISPLAY");
  display->runtime = getenv("XDG_RUNTIME_DIR");
  if (!display->wayland || !display->runtime)
    return domain_outcome(MACHINE_NO_WAYLAND);
  return domain_outcome(MACHINE_OK);
}

static struct machine_status file_(struct path* path, const char* name)
{
  const struct storage_status joined = storage_join(path, name);
  if (joined.code != STORAGE_OK)
    return (struct machine_status){.code = MACHINE_STORAGE,
                                   .cause.storage = joined};
  return domain_outcome(MACHINE_OK);
}

static struct machine_status media_(const struct request* request,
                                    struct path* copy)
{
  const struct storage_status imported = storage_import(request->iso, copy);
  if (imported.code != STORAGE_OK)
    return (struct machine_status){.code = MACHINE_STORAGE,
                                   .cause.storage = imported};
  return domain_outcome(MACHINE_OK);
}

struct machine_status define_prepare(virConnectPtr connection,
                                     struct definition* definition)
{
  const struct request* request = definition->request;
  struct guest guest = {.name = request->name,
                        .cpu = request->cpu,
                        .ram = request->ram,
                        .network = definition->network};
  struct path iso;
  struct path disk = definition->directory;
  struct path firmware = definition->directory;
  struct machine_status status = display_(&guest.display);
  if (status.code == MACHINE_OK)
    status = media_(request, &iso);
  if (status.code == MACHINE_OK)
    status = file_(&disk, STORAGE_DISK);
  if (status.code == MACHINE_OK)
    status = file_(&firmware, STORAGE_FIRMWARE);
  if (status.code == MACHINE_OK)
    status = disk_create(connection,
                         &(struct disk){.name = request->name,
                                        .directory = &definition->directory,
                                        .bytes = request->disk});
  if (status.code != MACHINE_OK)
    return status;
  guest.iso = iso.text;
  guest.disk = disk.text;
  guest.firmware = firmware.text;
  definition->xml = xml_domain(&guest);
  if (!definition->xml)
    return (struct machine_status){.code = MACHINE_DESCRIBE,
                                   .cause.errnum = errno};
  return status;
}
