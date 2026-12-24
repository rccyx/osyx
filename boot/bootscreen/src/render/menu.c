#include "../command.h"
#include "render.h"

#include <stdbool.h>

struct icon
{
  const char* source;
  const char* target;
};

static const struct icon TOOLS[] = {
    {"restart.png", "refind/icons/func_reset.png"},
    {"firmware.png", "refind/icons/func_firmware.png"},
    {"shutdown.png", "refind/icons/func_shutdown.png"},
};

static struct status primary_(const struct theme* theme)
{
  struct target output;
  const struct status named = render_target(
      (struct join){theme->output.text, "refind/icons/osyx.png"}, &output);
  if (named.code != STATUS_OK) {
    return named;
  }

  const char* const argv[] = {
      "magick",  theme->logo.text, "-trim",  "+repage",   "-resize",
      "136x136", "-background",    "none",   "-gravity",  "center",
      "-extent", "192x192+0+24",   "-strip", output.text, NULL,
  };
  return command_run(argv);
}

static struct status selection_(const struct theme* theme, bool primary)
{
  struct target output;
  const struct status named = render_target(
      (struct join){theme->output.text, primary ? "refind/selection-big.png"
                                                : "refind/selection-small.png"},
      &output);
  if (named.code != STATUS_OK) {
    return named;
  }

  const char* const argv[] = {
      "magick",
      "-size",
      primary ? "216x216" : "96x96",
      "xc:none",
      "-fill",
      theme->accent,
      "-draw",
      primary ? "roundrectangle 90,165 125,167 1.5,1.5"
              : "roundrectangle 36,62 59,64 1.5,1.5",
      "-strip",
      output.text,
      NULL,
  };
  return command_run(argv);
}

static struct status tool_(const struct theme* theme, const struct icon* icon)
{
  struct path source;
  struct target output;

  struct status status =
      fs_join((struct join){theme->icons.text, icon->source}, &source);

  if (status.code == STATUS_OK) {
    status =
        render_target((struct join){theme->output.text, icon->target}, &output);
  }

  if (status.code != STATUS_OK) {
    return status;
  }

  const char* const argv[] = {
      "magick",      source.text, "-trim",     "+repage",   "-resize",
      "32x32",       "-fill",     "white",     "-colorize", "100",
      "-background", "none",      "-gravity",  "center",    "-extent",
      "72x72+0+16",  "-strip",    output.text, NULL,
  };
  return command_run(argv);
}

static struct status background_(const struct theme* theme)
{
  struct path source;
  struct target output;

  struct status status = fs_join(
      (struct join){theme->output.text, "plymouth/background.png"}, &source);

  if (status.code == STATUS_OK) {
    status = render_target(
        (struct join){theme->output.text, "refind/background.png"}, &output);
  }

  if (status.code != STATUS_OK) {
    return status;
  }

  const char* const argv[] = {
      "magick", source.text, "-strip", output.text, NULL,
  };
  return command_run(argv);
}

struct status render_menu(const struct theme* theme)
{
  struct status status = background_(theme);

  if (status.code == STATUS_OK) {
    status = primary_(theme);
  }

  if (status.code == STATUS_OK) {
    status = selection_(theme, true);
  }

  if (status.code == STATUS_OK) {
    status = selection_(theme, false);
  }

  for (size_t index = 0;
       status.code == STATUS_OK && index < sizeof TOOLS / sizeof *TOOLS;
       ++index)
  {
    status = tool_(theme, &TOOLS[index]);
  }

  return status;
}