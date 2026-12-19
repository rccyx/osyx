#include "storage/failure.h"
#include "storage/storage.h"

#include <errno.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static struct storage_status concatenate_(struct path* path,
                                          const char* const* parts)
{
  size_t length = 0;
  for (const char* const* part = parts; *part; ++part)
    length += strlen(*part);
  if (length >= sizeof path->text)
    return storage_fail(
        (struct site){.code = STORAGE_TOO_LONG, .path = parts[0]});
  char* end = path->text;
  for (const char* const* part = parts; *part; ++part)
    end = stpcpy(end, *part);
  return (struct storage_status){.code = STORAGE_OK};
}

static bool made_(const char* path)
{
  return !mkdir(path, 0700) || errno == EEXIST;
}

struct storage_status storage_root(enum root root, struct path* path)
{
  static const struct
  {
    const char* variable;
    const char* suffix;
    const char* fallback;
  } roots[] = {
      [ROOT_STATE] = {"XDG_STATE_HOME", "/osyx/vm", "/.local/state/osyx/vm"},
      [ROOT_ISO] = {"XDG_DATA_HOME", "/osyx/vm/iso",
                    "/.local/share/osyx/vm/iso"},
  };
  const char* xdg = getenv(roots[root].variable);
  // the XDG spec says relative values are invalid and must be ignored.
  if (xdg && xdg[0] == '/')
    return concatenate_(path,
                        (const char* const[]){xdg, roots[root].suffix, NULL});
  const char* home = getenv("HOME");
  if (!home || home[0] != '/')
    return storage_fail((struct site){.code = STORAGE_NO_HOME});
  return concatenate_(path,
                      (const char* const[]){home, roots[root].fallback, NULL});
}

struct storage_status storage_join(struct path* path, const char* name)
{
  struct path joined;
  const struct storage_status status =
      concatenate_(&joined, (const char* const[]){path->text, "/", name, NULL});
  if (status.code == STORAGE_OK)
    *path = joined;
  return status;
}

struct storage_status storage_make(const struct path* path)
{
  struct path partial = *path;
  for (char* slash = strchr(partial.text + 1, '/'); slash;
       slash = strchr(slash + 1, '/'))
  {
    *slash = '\0';
    if (!made_(partial.text))
      return storage_fail((struct site){.code = STORAGE_FAILED,
                                        .step = "create",
                                        .path = partial.text});
    *slash = '/';
  }
  if (!made_(partial.text))
    return storage_fail((struct site){.code = STORAGE_FAILED,
                                      .step = "create",
                                      .path = partial.text});
  return (struct storage_status){.code = STORAGE_OK};
}

struct storage_status storage_claim(const struct path* path)
{
  if (!mkdir(path->text, 0700))
    return (struct storage_status){.code = STORAGE_OK};
  // a directory without a machine is what a failed delete leaves behind.
  const bool leftover = errno == EEXIST;
  return storage_fail(
      (struct site){.code = leftover ? STORAGE_LEFTOVER : STORAGE_FAILED,
                    .step = "create",
                    .path = path->text});
}

struct storage_status storage_remove(const struct path* directory)
{
  static const char* const files[] = {STORAGE_DISK, STORAGE_FIRMWARE};
  for (size_t i = 0; i < sizeof files / sizeof *files; ++i) {
    struct path file = *directory;
    const struct storage_status joined = storage_join(&file, files[i]);
    if (joined.code != STORAGE_OK)
      return joined;
    if (unlink(file.text) && errno != ENOENT)
      return storage_fail((struct site){.code = STORAGE_FAILED,
                                        .step = "remove",
                                        .path = file.text});
  }
  if (rmdir(directory->text) && errno != ENOENT)
    return storage_fail((struct site){.code = STORAGE_FAILED,
                                      .step = "remove",
                                      .path = directory->text});
  return (struct storage_status){.code = STORAGE_OK};
}
