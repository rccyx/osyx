#include "filesystem.h"

#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

struct walk
{
  struct directory directory;
  struct traversal traversal;
};

static bool walk_directory_(struct walk walk);

static bool scan_subdirectory_(struct walk walk, const char* name)
{
  int child = openat(walk.directory.fd, name,
                     O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC);
  if (child < 0)
    return errno == ENOENT;
  const char* prefix = walk.directory.prefix;
  char* path = *prefix ? join(prefix, name) : strdup(name);
  if (!path) {
    close(child);
    return false;
  }
  walk.directory = (struct directory){.fd = child, .prefix = path};
  bool ok = walk_directory_(walk);
  free(path);
  return ok;
}

static bool collect_file_(struct walk walk, const char* name)
{
  if (!walk.traversal.files)
    return true;
  const char* prefix = walk.directory.prefix;
  char* path = *prefix ? join(prefix, name) : strdup(name);
  if (!path)
    return false;
  bool ok = add_path(walk.traversal.files, path);
  free(path);
  return ok;
}

static bool visit_entry_(struct walk walk, const char* name)
{
  if (!strcmp(name, ".") || !strcmp(name, "..") || !strcmp(name, ".git"))
    return true;
  struct stat st;
  if (fstatat(walk.directory.fd, name, &st, AT_SYMLINK_NOFOLLOW) < 0)
    return errno == ENOENT;
  if (S_ISDIR(st.st_mode))
    return scan_subdirectory_(walk, name);
  return collect_file_(walk, name);
}

static bool list_entries_(struct walk walk, DIR* stream)
{
  if (walk.traversal.enter &&
      !walk.traversal.enter(walk.traversal.context, walk.directory))
    return false;
  for (;;) {
    errno = 0;
    struct dirent* entry = readdir(stream);
    if (!entry)
      return errno == 0;
    if (!visit_entry_(walk, entry->d_name))
      return false;
  }
}

static bool walk_directory_(struct walk walk)
{
  DIR* stream = fdopendir(walk.directory.fd);
  if (!stream) {
    close(walk.directory.fd);
    return false;
  }
  bool ok = list_entries_(walk, stream);
  closedir(stream);
  return ok;
}

bool traverse(int root, struct traversal traversal)
{
  int fd = openat(root, ".", O_RDONLY | O_DIRECTORY | O_CLOEXEC);
  if (fd < 0)
    return false;
  return walk_directory_(
      (struct walk){.directory = {fd, ""}, .traversal = traversal});
}
