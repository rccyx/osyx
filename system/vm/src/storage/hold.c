#include "storage/failure.h"
#include "storage/storage.h"

#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdbool.h>
#include <sys/file.h>
#include <sys/stat.h>
#include <unistd.h>

// a directory nobody holds a lock on is what a crashed run left behind.
static struct storage_status reap_(const struct path* root)
{
  DIR* entries = opendir(root->text);
  if (!entries)
    return storage_fail((struct site){.code = STORAGE_FAILED,
                                      .step = "read",
                                      .path = root->text});
  struct storage_status reaped = {.code = STORAGE_OK};
  for (struct dirent* entry; (entry = readdir(entries));) {
    struct path directory = *root;
    if (entry->d_name[0] == '.' ||
        storage_join(&directory, entry->d_name).code != STORAGE_OK)
      continue;
    const int fd = open(directory.text, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (fd < 0)
      continue;
    if (!flock(fd, LOCK_EX | LOCK_NB)) {
      const struct storage_status removed = storage_remove(&directory);
      if (removed.code != STORAGE_OK)
        reaped = removed;
    }
    close(fd);
  }
  closedir(entries);
  return reaped;
}

static struct storage_status lock_(struct hold* hold)
{
  if (mkdir(hold->directory.text, 0700)) {
    const bool live = errno == EEXIST;
    return storage_fail(
        (struct site){.code = live ? STORAGE_LEFTOVER : STORAGE_FAILED,
                      .step = "create",
                      .path = hold->directory.text});
  }
  hold->fd = open(hold->directory.text, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
  if (hold->fd < 0 || flock(hold->fd, LOCK_EX))
    return storage_fail((struct site){.code = STORAGE_FAILED,
                                      .step = "lock",
                                      .path = hold->directory.text});
  return (struct storage_status){.code = STORAGE_OK};
}

// the area lock keeps reaping and claiming apart, so a run never reaps a
// directory another run created but hasn't locked yet.
struct storage_status storage_hold(struct hold* hold)
{
  hold->fd = -1;
  struct path root;
  struct storage_status status = storage_root(ROOT_STATE, &root);
  if (status.code == STORAGE_OK)
    status = storage_join(&root, ".ephemeral");
  if (status.code == STORAGE_OK)
    status = storage_make(&root);
  if (status.code != STORAGE_OK)
    return status;
  const int area = open(root.text, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
  if (area < 0 || flock(area, LOCK_EX)) {
    status = storage_fail((struct site){.code = STORAGE_FAILED,
                                        .step = "lock",
                                        .path = root.text});
    if (area >= 0)
      close(area);
    return status;
  }
  hold->reaped = reap_(&root);
  hold->directory = root;
  status = storage_join(&hold->directory, hold->name);
  if (status.code == STORAGE_OK)
    status = lock_(hold);
  close(area);
  return status;
}
