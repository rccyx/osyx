#include "filesystem.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

char* join(const char* left, const char* right)
{
  char* path = NULL;
  if (asprintf(&path, "%s/%s", left, right) < 0)
    return NULL;
  return path;
}

static bool ensure_directory_(const char* path)
{
  if (mkdir(path, 0700) == 0)
    return true;
  struct stat st;
  if (errno != EEXIST || lstat(path, &st) < 0)
    return false;
  if (S_ISDIR(st.st_mode))
    return true;
  errno = ENOTDIR;
  return false;
}

bool make_dirs(const char* path)
{
  char* copy = strdup(path);
  if (!copy)
    return false;
  bool created = true;
  for (char* p = copy + 1;; ++p) {
    if (*p != '/' && *p != '\0')
      continue;
    char saved = *p;
    *p = '\0';
    created = ensure_directory_(copy);
    if (!created)
      break;
    *p = saved;
    if (!saved)
      break;
  }
  free(copy);
  return created;
}

static bool valid_component_(const char* part, size_t length)
{
  for (size_t i = 0; i < length; i++)
    if ((unsigned char)part[i] < 32U || part[i] == 127)
      return false;
  return length != 0;
}

bool allowed_path(const char* path)
{
  const char* part = path;
  for (;;) {
    size_t length = strcspn(part, "/");
    if (!valid_component_(part, length))
      return false;
    if ((length == 1 && *part == '.') ||
        (length == 2 && !strncmp(part, "..", 2)) ||
        (length == 4 && !strncmp(part, ".git", 4)))
      return false;
    if (!part[length])
      return !strcmp(part, ".gpg-id") ||
             (length > 4 && !strcmp(part + length - 4, ".gpg"));
    part += length + 1;
  }
}

bool add_path(struct paths* paths, const char* path)
{
  char* copy = strdup(path);
  if (!copy)
    return false;
  char** items = reallocarray(paths->items, paths->count + 1, sizeof(*items));
  if (!items) {
    free(copy);
    return false;
  }
  paths->items = items;
  paths->items[paths->count++] = copy;
  return true;
}

void free_paths(struct paths* paths)
{
  for (size_t i = 0; i < paths->count; ++i)
    free(paths->items[i]);
  free(paths->items);
  *paths = (struct paths){0};
}

bool is_marker(const char* path)
{
  const char* base = strrchr(path, '/');
  return !strcmp(base ? base + 1 : path, ".gpg-id");
}
