#include "theme.h"

#include "check.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// every case stops before the font lookup, so no test depends on the host's
// fonts
static struct status load_(const char* toml)
{
  char root[] = "/tmp/bootscreen-theme-XXXXXX";
  check(mkdtemp(root) != NULL);
  check(setenv("XDG_CONFIG_HOME", root, 1) == 0);
  char path[256];
  snprintf(path, sizeof path, "%s/osyx/bootscreen", root);
  check(fs_create(path).code == STATUS_OK);
  snprintf(path, sizeof path, "%s/osyx/bootscreen/theme.toml", root);
  FILE* file = fopen(path, "w");
  check(file != NULL);
  check(fputs(toml, file) >= 0);
  check(fclose(file) == 0);
  struct theme theme;
  const struct status status = theme_load(root, &theme);
  check(fs_remove(root).code == STATUS_OK);
  return status;
}

static void rejects_missing_accent(void)
{
  const struct status status = load_("[theme]\n"
                                     "tint = \"#080909\"\n"
                                     "wallpaper = \"/usr/share/onyx.jpeg\"\n");
  check(status.code == STATUS_THEME);
  check(strstr(status.subject, "accent") != NULL);
}

static void rejects_short_color(void)
{
  const struct status status = load_("[theme]\n"
                                     "tint = \"#fff\"\n"
                                     "accent = \"#b8bab4\"\n");
  check(status.code == STATUS_THEME);
}

static void rejects_unquoted_value(void)
{
  const struct status status = load_("[theme]\n"
                                     "tint = #080909\n"
                                     "accent = \"#b8bab4\"\n");
  check(status.code == STATUS_THEME);
}

static void ignores_keys_outside_the_theme_table(void)
{
  const struct status status = load_("[flavor]\n"
                                     "tint = \"#080909\"\n"
                                     "accent = \"#b8bab4\"\n");
  check(status.code == STATUS_THEME);
}

static void rejects_text_after_the_closing_quote(void)
{
  const struct status status = load_("[theme]\n"
                                     "tint = \"#080909\" trailing\n"
                                     "accent = \"#b8bab4\"\n");
  check(status.code == STATUS_THEME);
}

// both colors parse, so the failure moves on to the missing wallpaper
static void reads_colors_with_comments_and_spacing(void)
{
  const struct status status =
      load_("# written by flavors\n"
            "  [ theme ]  \n"
            "tint=\"#080909\"   # onyx\n"
            "\taccent = \"#B8BAB4\"\n"
            "wallpaper = \"/nonexistent/résumé wallpaper.jpeg\"\n");
  check(status.code == STATUS_SYSTEM);
  check(strstr(status.subject, "résumé wallpaper.jpeg") != NULL);
}

static void rejects_relative_wallpaper(void)
{
  const struct status status = load_("[theme]\n"
                                     "tint = \"#080909\"\n"
                                     "accent = \"#b8bab4\"\n"
                                     "wallpaper = \"onyx.jpeg\"\n");
  check(status.code == STATUS_SYSTEM);
}

int main(void)
{
  rejects_missing_accent();
  rejects_short_color();
  rejects_unquoted_value();
  ignores_keys_outside_the_theme_table();
  rejects_text_after_the_closing_quote();
  reads_colors_with_comments_and_spacing();
  rejects_relative_wallpaper();
}
