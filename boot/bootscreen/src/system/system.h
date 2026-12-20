#ifndef BOOTSCREEN_SYSTEM_H
#define BOOTSCREEN_SYSTEM_H

#include "../status.h"

// both run as root: initial from package/boot, apply from the socket service
__attribute__((warn_unused_result)) struct status
system_initial(const char* directory);
__attribute__((warn_unused_result)) struct status system_apply(void);

#endif
