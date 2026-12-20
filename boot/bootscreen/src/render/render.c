#include "render.h"

#include "../command.h"

#include <stdio.h>

static struct status directory_(const struct theme* theme, const char* name)
{
  struct path path;
  const struct status joined =
      fs_join((struct join){theme->output.text, name}, &path);
  if (joined.code != STATUS_OK) {
    return joined;
  }
  return fs_create(path.text);
}

static struct status background_(const struct theme* theme)
{
  char geometry[32];
  char fit[40];
  struct target output;
  snprintf(geometry, sizeof geometry, "%dx%d", RENDER_WIDTH, RENDER_HEIGHT);
  snprintf(fit, sizeof fit, "%s^", geometry);
  const struct status joined = render_target(
      (struct join){theme->output.text, "plymouth/background.png"}, &output);
  if (joined.code != STATUS_OK) {
    return joined;
  }
  const char* const argv[] = {
      "magick",
      theme->wallpaper.text,
      "-auto-orient",
      "-resize",
      fit,
      "-gravity",
      "center",
      "-extent",
      geometry,
      "-alpha",
      "off",
      "-blur",
      "0x18",
      "-fill",
      theme->tint,
      "-colorize",
      "54%",
      "-background",
      theme->tint,
      "-vignette",
      "0x120",
      "-alpha",
      "remove",
      "-strip",
      output.text,
      NULL,
  };
  return command_run(argv);
}

struct status render_target(struct join join, struct target* target)
{
  struct path path;
  const struct status joined = fs_join(join, &path);
  if (joined.code != STATUS_OK) {
    return joined;
  }
  snprintf(target->text, sizeof target->text, "PNG32:%s", path.text);
  return status_ok();
}

struct status render_generate(const struct theme* theme)
{
  struct status status = directory_(theme, "refind/icons");
  if (status.code == STATUS_OK) {
    status = directory_(theme, "plymouth");
  }
  if (status.code == STATUS_OK) {
    status = background_(theme);
  }
  if (status.code == STATUS_OK) {
    status = render_menu(theme);
  }
  if (status.code == STATUS_OK) {
    status = render_splash(theme);
  }
  return status;
}
