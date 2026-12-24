#include "disks.h"

#include <errno.h>
#include <mntent.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/statvfs.h>

static const struct scan_status OUT_OF_MEMORY = {SCAN_OUT_OF_MEMORY, ENOMEM};

static bool under_(const char* path, const char* directory)
{
  return !strncmp(path, directory, strlen(directory));
}

static bool memory_(const struct mntent* mount)
{
  return !strcmp(mount->mnt_type, "tmpfs") && !strcmp(mount->mnt_dir, "/tmp");
}

static bool watched_(const struct mntent* mount)
{
  if (hasmntopt(mount, MNTOPT_RO) || under_(mount->mnt_dir, "/media/") ||
      under_(mount->mnt_dir, "/run/media/"))
    return false;
  // fuse mounts without a name of their own list /dev/fuse as their device
  const bool device = under_(mount->mnt_fsname, "/dev/") &&
                      strcmp(mount->mnt_fsname, "/dev/fuse") != 0;
  return device || memory_(mount);
}

static const char* identify_(const struct mntent* mount)
{
  return memory_(mount) ? mount->mnt_dir : mount->mnt_fsname;
}

static struct disk* find_(const struct disks* disks, const char* id)
{
  for (size_t i = 0; i < disks->count; i++)
    if (!strcmp(disks->items[i].id, id))
      return &disks->items[i];
  return NULL;
}

static struct scan_status add_(struct disks* disks, const struct mntent* mount)
{
  struct disk* items =
      reallocarray(disks->items, disks->count + 1, sizeof(*items));
  if (!items)
    return OUT_OF_MEMORY;
  disks->items = items;

  char* id = strdup(identify_(mount));
  if (!id)
    return OUT_OF_MEMORY;
  char* path = strdup(mount->mnt_dir);
  if (!path) {
    free(id);
    return OUT_OF_MEMORY;
  }
  items[disks->count++] =
      (struct disk){.id = id, .path = path, .present = true};
  return (struct scan_status){SCAN_OK, 0};
}

static struct scan_status restore_(struct disk* disk, const char* path)
{
  char* copy = strdup(path);
  if (!copy)
    return OUT_OF_MEMORY;
  free(disk->path);
  disk->path = copy;
  disk->present = true;
  return (struct scan_status){SCAN_OK, 0};
}

static struct scan_status track_(struct disks* disks,
                                 const struct mntent* mount)
{
  struct disk* disk = find_(disks, identify_(mount));
  if (!disk)
    return add_(disks, mount);
  // bind mounts and subvolumes share the space of the first mount
  if (disk->present)
    return (struct scan_status){SCAN_OK, 0};
  return restore_(disk, mount->mnt_dir);
}

static struct scan_status read_mounts_(struct disks* disks, FILE* table)
{
  for (;;) {
    const struct mntent* mount = getmntent(table);
    if (!mount) {
      const int errnum = errno;
      return ferror(table) ? (struct scan_status){SCAN_READ_FAILED, errnum}
                           : (struct scan_status){SCAN_OK, 0};
    }
    if (!watched_(mount))
      continue;
    const struct scan_status status = track_(disks, mount);
    if (status.code != SCAN_OK)
      return status;
  }
}

static void measure_(struct disk* disk)
{
  struct statvfs fs;
  if (statvfs(disk->path, &fs) < 0) {
    disk->errnum = errno;
    return;
  }
  disk->errnum = 0;
  // blocks reserved for root are neither used nor available to the user
  const uint64_t usable = fs.f_blocks - fs.f_bfree + fs.f_bavail;
  disk->space = (struct space){.total = usable * fs.f_frsize,
                               .available = fs.f_bavail * fs.f_frsize,
                               .files = fs.f_files,
                               .files_available = fs.f_favail};
}

struct scan_status scan_disks(struct disks* disks, const char* table)
{
  FILE* mounts = setmntent(table, "re");
  if (!mounts)
    return (struct scan_status){SCAN_OPEN_FAILED, errno};
  for (size_t i = 0; i < disks->count; i++)
    disks->items[i].present = false;
  const struct scan_status status = read_mounts_(disks, mounts);
  endmntent(mounts);
  if (status.code != SCAN_OK)
    return status;

  for (size_t i = 0; i < disks->count; i++) {
    struct disk* disk = &disks->items[i];
    if (disk->present)
      measure_(disk);
    else
      // a disk that comes back later starts over
      disk->state = (struct disk_state){0};
  }
  return status;
}

void free_disks(struct disks* disks)
{
  for (size_t i = 0; i < disks->count; i++) {
    free(disks->items[i].id);
    free(disks->items[i].path);
  }
  free(disks->items);
  *disks = (struct disks){0};
}
