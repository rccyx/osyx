#ifndef BOOTSCREEN_RENDER_H
#define BOOTSCREEN_RENDER_H

#include "../fs.h"
#include "../status.h"

#define RENDER_WIDTH 1920
#define RENDER_HEIGHT 1080
#define RENDER_FRAMES 60

struct theme
{
  struct path output;
  struct path wallpaper;
  struct path font;
  struct path icons;
  struct path logo;
  char tint[8];
  char accent[8];
};

// a magick output argument, PNG32: forces RGBA so assets_check accepts it
struct target
{
  char text[PATH_MAX + 8];
};

__attribute__((warn_unused_result)) struct status
render_generate(const struct theme* theme);
__attribute__((warn_unused_result)) struct status
render_target(struct join join, struct target* target);
__attribute__((warn_unused_result)) struct status
render_menu(const struct theme* theme);
__attribute__((warn_unused_result)) struct status
render_splash(const struct theme* theme);

#endif
