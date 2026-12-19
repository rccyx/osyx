#ifndef SYNC_GPG_INTERNAL_H
#define SYNC_GPG_INTERNAL_H

#include "gpg.h"

__attribute__((warn_unused_result)) struct child
gpg_armor(const char* operation, int fd);
__attribute__((warn_unused_result)) enum validation check_armor(int fd,
                                                                int binary);

#define INSPECTION_HOME "/proc/self/cwd/.git/secrets-sync-gpg"

#endif
