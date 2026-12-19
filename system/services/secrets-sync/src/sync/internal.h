#ifndef SYNC_INTERNAL_H
#define SYNC_INTERNAL_H

#include "sync.h"

__attribute__((warn_unused_result)) enum failure
check_root_marker(struct store* store, bool refresh);
#endif
