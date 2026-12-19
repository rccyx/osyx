#ifndef SYNC_SYNC_H
#define SYNC_SYNC_H

#include "filesystem/filesystem.h"
#include "git/git.h"
#include "gpg/gpg.h"

struct unresolved_file
{
  char* path;
  enum validation reason;
};

struct rejections
{
  size_t count;
  size_t reasons[UNSUPPORTED + 1];
  // borrowed from the current scan until the batch is reported
  const char* path;
};

struct store
{
  int root;
  struct repository repo;
  struct recipients keys;
  struct unresolved_file* unresolved;
  size_t unresolved_count;
  struct rejections rejected;
};

__attribute__((warn_unused_result)) enum failure
reconcile(struct store* store, struct changes* changes);
void store_close(struct store* store);

#endif
