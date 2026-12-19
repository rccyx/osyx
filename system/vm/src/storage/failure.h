#ifndef VM_STORAGE_FAILURE_H
#define VM_STORAGE_FAILURE_H

#include "storage/storage.h"

struct site
{
  enum storage_code code;
  const char* step;
  const char* path;
};

// reads errno before anything else, so call it right after the failed
// system call. errno only lands in the status for STORAGE_FAILED.
__attribute__((warn_unused_result)) struct storage_status
storage_fail(struct site site);

#endif
