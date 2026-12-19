#ifndef VM_STORAGE_STORAGE_H
#define VM_STORAGE_STORAGE_H

#include <limits.h>

// the files a machine directory holds. nothing else in it is ever removed.
#define STORAGE_DISK "disk.qcow2"
#define STORAGE_FIRMWARE "vars.fd"

struct path
{
  char text[PATH_MAX];
};

enum root
{
  // machines, their disks and firmware settings
  ROOT_STATE,
  // imported installation media
  ROOT_ISO
};

enum storage_code
{
  STORAGE_OK = 0,
  // neither the XDG variable nor HOME is an absolute path
  STORAGE_NO_HOME,
  STORAGE_TOO_LONG,
  // a system call failed, the cause is in errnum
  STORAGE_FAILED,
  STORAGE_NOT_FILE,
  // a different file already holds the ISO's name
  STORAGE_CONFLICT,
  // a machine directory exists without its machine
  STORAGE_LEFTOVER
};

struct storage_status
{
  enum storage_code code;
  // what was being done when a system call failed, like "copy"
  const char* step;
  int errnum;
  struct path path;
};

__attribute__((warn_unused_result)) struct storage_status
storage_root(enum root root, struct path* path);
__attribute__((warn_unused_result)) struct storage_status
storage_join(struct path* path, const char* name);
// creates the directory and its missing parents, private to the user.
__attribute__((warn_unused_result)) struct storage_status
storage_make(const struct path* path);
// creates a machine directory, refusing one that already exists.
__attribute__((warn_unused_result)) struct storage_status
storage_claim(const struct path* path);
// removes the machine files above, then the directory itself.
__attribute__((warn_unused_result)) struct storage_status
storage_remove(const struct path* directory);

// copies an ISO from any path into the managed directory once and writes
// the copy's path. the same file again reuses the copy.
__attribute__((warn_unused_result)) struct storage_status
storage_import(const char* source, struct path* copy);

struct hold
{
  const char* name;
  // set on success: the throwaway machine's directory, locked through fd
  // until the caller closes it
  struct path directory;
  int fd;
  // removing a directory a crashed run left behind failed, which doesn't
  // stop this run
  struct storage_status reaped;
};

// creates and locks a throwaway machine's directory. STORAGE_LEFTOVER
// means a live run holds that name.
__attribute__((warn_unused_result)) struct storage_status
storage_hold(struct hold* hold);

#endif
