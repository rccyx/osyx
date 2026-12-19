#include "storage/failure.h"

#include <errno.h>
#include <stddef.h>

struct storage_status storage_fail(struct site site)
{
  const int errnum = errno;
  struct storage_status status = {.code = site.code, .step = site.step};
  if (site.code == STORAGE_FAILED)
    status.errnum = errnum;
  // a path too long to keep is cut, the report still points at it.
  size_t i = 0;
  for (; site.path && site.path[i] && i < sizeof status.path.text - 1; ++i)
    status.path.text[i] = site.path[i];
  status.path.text[i] = '\0';
  return status;
}
