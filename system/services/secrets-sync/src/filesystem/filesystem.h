#ifndef SYNC_FILESYSTEM_H
#define SYNC_FILESYSTEM_H

#include "error.h"

#include <stdbool.h>
#include <stddef.h>

struct paths
{
  char** items;
  size_t count;
};

struct changes
{
  struct paths paths;
  bool full;
  bool retry;
};

struct directory
{
  int fd;
  const char* prefix;
};

struct traversal
{
  struct paths* files;
  bool (*enter)(void*, struct directory);
  void* context;
};

__attribute__((warn_unused_result)) char* join(const char* left,
                                               const char* right);
__attribute__((warn_unused_result)) bool make_dirs(const char* path);
bool is_marker(const char* path);
bool allowed_path(const char* path);
__attribute__((warn_unused_result)) int snapshot(int root, const char* path);
__attribute__((warn_unused_result)) int memory_file(void);
__attribute__((warn_unused_result)) bool add_path(struct paths* paths,
                                                  const char* path);
void free_paths(struct paths* paths);
__attribute__((warn_unused_result)) bool traverse(int root,
                                                  struct traversal traversal);

#endif
