#ifndef SYNC_GIT_H
#define SYNC_GIT_H

#include "error.h"

#include <stdbool.h>
#include <stddef.h>

struct paths;
struct recipients;

struct repository
{
  char* branch;
  char* head;
  char* audited;
  bool pending;
};

enum edit_kind
{
  SKIP_PATH,
  REMOVE_PATH,
  WRITE_BLOB
};

struct edit
{
  enum edit_kind kind;
  const char* path;
  char* oid;
};

struct patch
{
  struct edit* edits;
  size_t count;
};

__attribute__((warn_unused_result)) enum failure
repository_refresh(struct repository* repo);
__attribute__((warn_unused_result)) enum failure
repository_audit(struct repository* repo, const struct recipients* keys);
__attribute__((warn_unused_result)) enum failure
repository_push(struct repository* repo);
__attribute__((warn_unused_result)) enum failure
repository_commit(struct repository* repo, const struct patch* patch);
__attribute__((warn_unused_result)) enum failure
tracked_paths(const char* head, struct paths* paths);
__attribute__((warn_unused_result)) enum failure store_blob(int fd, char** oid);
#endif
