#ifndef SYNC_DAEMON_H
#define SYNC_DAEMON_H

#include "error.h"

__attribute__((warn_unused_result)) enum failure daemon_loop(int root,
                                                             const char* path);

#endif
