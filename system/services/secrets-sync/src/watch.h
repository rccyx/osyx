#ifndef SYNC_WATCH_H
#define SYNC_WATCH_H

#include "filesystem/filesystem.h"

struct watch_entry
{
  int wd;
  char* path;
};

struct watcher
{
  int fd;
  struct watch_entry* entries;
  size_t count;
};

__attribute__((warn_unused_result)) bool watcher_open(struct watcher* watcher,
                                                      int root);
void watcher_close(struct watcher* watcher);
__attribute__((warn_unused_result)) bool watcher_read(struct watcher* watcher,
                                                      struct changes* changes);

#endif
