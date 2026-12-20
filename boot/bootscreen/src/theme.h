#ifndef BOOTSCREEN_THEME_H
#define BOOTSCREEN_THEME_H

#include "fs.h"
#include "render/render.h"
#include "status.h"

// the raw theme.toml, compared byte for byte to notice a change mid-sync
__attribute__((warn_unused_result)) struct status
theme_read(struct text* snapshot);
__attribute__((warn_unused_result)) struct status
theme_load(const char* output, struct theme* theme);

#endif
