#include "../command.h"
#include "render.h"

#include <stdbool.h>
#include <stdio.h>

struct tool
{
  const char* source;
  const char* target;
};

struct artwork
{
  const struct theme* theme;
  const struct tool* tool;
};

struct card
{
  struct path icon;
  struct target output;
};

static const struct tool TOOLS[] = {
    {"firmware.png", "refind/icons/func_firmware.png"},
    {"restart.png", "refind/icons/func_reset.png"},
    {"shutdown.png", "refind/icons/func_shutdown.png"},
};

static struct status card_(struct artwork artwork, struct card* card)
{
  const struct status icon =
      fs_join((struct join){artwork.theme->icons.text, artwork.tool->source},
              &card->icon);
  if (icon.code != STATUS_OK) {
    return icon;
  }
  return render_target(
      (struct join){artwork.theme->output.text, artwork.tool->target},
      &card->output);
}

static struct status primary_(const struct theme* theme)
{
  struct target output;
  const struct status named = render_target(
      (struct join){theme->output.text, "refind/icons/osyx.png"}, &output);
  if (named.code != STATUS_OK) {
    return named;
  }
  const char* const argv[] = {
      "magick",
      "-size",
      "324x324",
      "xc:none",
      "-fill",
      "rgba(0,0,0,0.24)",
      "-stroke",
      "none",
      "-draw",
      "roundrectangle 6,97.5 318,235.5 31.5,31.5",
      "-blur",
      "0x4.5",
      "(",
      "-size",
      "324x324",
      "gradient:rgba(255,255,255,0.18)-rgba(255,255,255,0.055)",
      "(",
      "-size",
      "324x324",
      "xc:none",
      "-fill",
      "white",
      "-draw",
      "roundrectangle 6,94.5 318,229.5 31.5,31.5",
      ")",
      "-compose",
      "DstIn",
      "-composite",
      ")",
      "-compose",
      "Over",
      "-composite",
      "-fill",
      "none",
      "-stroke",
      "rgba(255,255,255,0.36)",
      "-strokewidth",
      "1.5",
      "-draw",
      "roundrectangle 6,94.5 318,229.5 31.5,31.5",
      "-stroke",
      "rgba(255,255,255,0.12)",
      "-strokewidth",
      "0.75",
      "-draw",
      "roundrectangle 9,97.5 315,226.5 28.5,28.5",
      "-stroke",
      "rgba(255,255,255,0.30)",
      "-strokewidth",
      "1.125",
      "-draw",
      "path 'M 36,96 L 288,96'",
      "(",
      theme->logo.text,
      "-resize",
      "96x96",
      ")",
      "-gravity",
      "center",
      "-compose",
      "Over",
      "-composite",
      "-strip",
      output.text,
      NULL,
  };
  return command_run(argv);
}

static struct status selection_(const struct theme* theme, bool primary)
{
  const char* shape = primary
                          ? "roundrectangle 24,112.5 340.5,252 34.5,34.5"
                          : "roundrectangle 13.5,13.5 81.75,81.75 18.75,18.75";
  char glow[16];
  char edge[16];
  char fill[16];
  char line[16];
  snprintf(glow, sizeof glow, "%s24", theme->accent);
  snprintf(edge, sizeof edge, "%s68", theme->accent);
  snprintf(fill, sizeof fill, "%s20", theme->accent);
  snprintf(line, sizeof line, "%sd9", theme->accent);
  struct target output;
  const struct status joined = render_target(
      (struct join){theme->output.text, primary ? "refind/selection-big.png"
                                                : "refind/selection-small.png"},
      &output);
  if (joined.code != STATUS_OK) {
    return joined;
  }
  const char* const argv[] = {
      "magick",
      "-size",
      primary ? "364x364" : "96x96",
      "xc:none",
      "-fill",
      glow,
      "-stroke",
      edge,
      "-strokewidth",
      primary ? "4.5" : "3",
      "-draw",
      shape,
      "-blur",
      primary ? "0x5.25" : "0x3",
      "-fill",
      fill,
      "-stroke",
      line,
      "-strokewidth",
      "1.5",
      "-draw",
      shape,
      "-strip",
      output.text,
      NULL,
  };
  return command_run(argv);
}

static struct status tool_(const struct theme* theme, const struct tool* tool)
{
  struct card card;
  const struct status named = card_((struct artwork){theme, tool}, &card);
  if (named.code != STATUS_OK) {
    return named;
  }
  const char* const argv[] = {
      "magick",
      "-size",
      "72x72",
      "xc:none",
      "-fill",
      "rgba(0,0,0,0.22)",
      "-stroke",
      "none",
      "-draw",
      "roundrectangle 3,4.5 68.25,70.5 16.5,16.5",
      "-blur",
      "0x1.5",
      "(",
      "-size",
      "72x72",
      "gradient:rgba(255,255,255,0.19)-rgba(255,255,255,0.045)",
      "(",
      "-size",
      "72x72",
      "xc:none",
      "-fill",
      "white",
      "-draw",
      "roundrectangle 3,3 68.25,68.25 16.5,16.5",
      ")",
      "-compose",
      "DstIn",
      "-composite",
      ")",
      "-compose",
      "Over",
      "-composite",
      "-fill",
      "none",
      "-stroke",
      "rgba(255,255,255,0.30)",
      "-strokewidth",
      "1.125",
      "-draw",
      "roundrectangle 3,3 68.25,68.25 16.5,16.5",
      "-stroke",
      "rgba(255,255,255,0.11)",
      "-strokewidth",
      "0.75",
      "-draw",
      "roundrectangle 5.25,5.25 66,66 14.25,14.25",
      "(",
      "-background",
      "none",
      card.icon.text,
      "-resize",
      "32x32",
      "-fill",
      "white",
      "-colorize",
      "100",
      ")",
      "-gravity",
      "center",
      "-compose",
      "over",
      "-composite",
      "-strip",
      card.output.text,
      NULL,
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
      "magick",        source.text,
      "-font",         theme->font.text,
      "-pointsize",    "14",
      "-gravity",      "south",
      "-fill",         "rgba(255,255,255,0.55)",
      "-kerning",      "1.5",
      "-annotate",     "+0+60",
      "ENTER TO BOOT", "-strip",
      output.text,     NULL,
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
