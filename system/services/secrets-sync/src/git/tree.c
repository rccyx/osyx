#include "filesystem/filesystem.h"
#include "internal.h"

#include <stdlib.h>
#include <string.h>

enum failure tracked_paths(const char* head, struct paths* paths)
{
  if (!head)
    return SUCCESS;
  struct child child = git_run(
      (const char* const[]){"ls-tree", "-rz", "--name-only", head, NULL}, -1);
  size_t length = 0;
  char* names = child.launch_error || child.status
                    ? NULL
                    : read_stream(child.output, &length);
  close_child(&child);
  if (!names)
    return GIT_FAILURE;
  enum failure failure = SUCCESS;
  for (char* path = names; path < names + length; path += strlen(path) + 1) {
    if (allowed_path(path) && !add_path(paths, path)) {
      failure = io_failure("collect tracked paths");
      break;
    }
  }
  free(names);
  return failure;
}

enum failure store_blob(int fd, char** oid)
{
  struct child child =
      git_run((const char* const[]){"hash-object", "-w", "--stdin", NULL}, fd);
  *oid = child.launch_error || child.status ? NULL
                                            : read_stream(child.output, NULL);
  close_child(&child);
  if (!*oid)
    return GIT_FAILURE;
  (*oid)[strcspn(*oid, "\n")] = '\0';
  return SUCCESS;
}
