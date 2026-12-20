#ifndef BOOTSCREEN_FS_H
#define BOOTSCREEN_FS_H

#include "status.h"

#include <limits.h>
#include <stddef.h>

#define FS_TEXT_MAX 65536

struct path
{
  char text[PATH_MAX];
};

struct join
{
  const char* directory;
  const char* name;
};

struct text
{
  char bytes[FS_TEXT_MAX];
  size_t length;
};

__attribute__((warn_unused_result)) struct status fs_join(struct join join,
                                                          struct path* path);
__attribute__((warn_unused_result)) struct status
fs_create(const char* directory);
__attribute__((warn_unused_result)) struct status fs_remove(const char* path);
__attribute__((warn_unused_result)) struct status fs_read(const char* path,
                                                          struct text* text);
__attribute__((warn_unused_result)) struct status
fs_resource(const char* relative, struct path* path);
// the OSYX logo from brand/, or the copy package/boot installed
__attribute__((warn_unused_result)) struct status fs_logo(struct path* path);

#endif
