#include "theme.h"

#include "command.h"

#include <ctype.h>
#include <errno.h> // IWYU pragma: keep
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>

#define FAMILY "Plus Jakarta Sans"

struct slice
{
  const char* start;
  size_t length;
};

struct field
{
  const struct text* snapshot;
  const char* name;
};

static struct slice trim_(struct slice slice)
{
  while (slice.length > 0 && isspace((unsigned char)*slice.start)) {
    ++slice.start;
    --slice.length;
  }
  while (slice.length > 0 &&
         isspace((unsigned char)slice.start[slice.length - 1]))
  {
    --slice.length;
  }
  return slice;
}

static bool equals_(struct slice slice, const char* text)
{
  return slice.length == strlen(text) &&
         memcmp(slice.start, text, slice.length) == 0;
}

static struct slice split_(struct slice* rest, char separator)
{
  const char* end = memchr(rest->start, separator, rest->length);
  const size_t length = end ? (size_t)(end - rest->start) : rest->length;
  const struct slice head = {rest->start, length};
  const size_t used = end ? length + 1 : length;
  rest->start += used;
  rest->length -= used;
  return head;
}

// a quoted value with nothing but an optional comment after it
static bool quoted_(struct slice value, struct path* out)
{
  if (value.length < 2 || *value.start != '"') {
    return false;
  }
  const char* end = memchr(value.start + 1, '"', value.length - 1);
  if (end == NULL) {
    return false;
  }
  const char* stop = value.start + value.length;
  const struct slice tail =
      trim_((struct slice){end + 1, (size_t)(stop - end - 1)});
  const size_t length = (size_t)(end - value.start - 1);
  if ((tail.length > 0 && *tail.start != '#') || length >= sizeof out->text) {
    return false;
  }
  memcpy(out->text, value.start + 1, length);
  out->text[length] = '\0';
  return true;
}

// the first assignment of the key inside [theme] decides, valid or not
static bool assignment_(struct field field, struct path* value)
{
  struct slice rest = {field.snapshot->bytes, field.snapshot->length};
  bool section = false;
  while (rest.length > 0) {
    const struct slice line = trim_(split_(&rest, '\n'));
    if (line.length == 0 || *line.start == '#') {
      continue;
    }
    if (*line.start == '[' && line.start[line.length - 1] == ']') {
      const struct slice name = {line.start + 1, line.length - 2};
      section = equals_(trim_(name), "theme");
      continue;
    }
    const char* equals = memchr(line.start, '=', line.length);
    if (!section || equals == NULL) {
      continue;
    }
    const char* stop = line.start + line.length;
    const struct slice key = {line.start, (size_t)(equals - line.start)};
    if (equals_(trim_(key), field.name)) {
      const struct slice raw = {equals + 1, (size_t)(stop - equals - 1)};
      return quoted_(trim_(raw), value);
    }
  }
  return false;
}

static struct status field_(struct field field, struct path* value)
{
  if (assignment_(field, value)) {
    return status_ok();
  }
  char subject[64];
  snprintf(subject, sizeof subject, "theme.toml: theme.%s", field.name);
  return status_fail((struct cause){STATUS_THEME, subject});
}

static struct status color_(struct field field, char* color)
{
  struct path value = {.text = ""};
  const struct status loaded = field_(field, &value);
  if (loaded.code != STATUS_OK) {
    return loaded;
  }
  bool valid = strlen(value.text) == 7 && value.text[0] == '#';
  for (size_t index = 1; valid && index < 7; ++index) {
    valid = isxdigit((unsigned char)value.text[index]) != 0;
  }
  if (!valid) {
    char subject[64];
    snprintf(subject, sizeof subject, "theme.%s must use #RRGGBB", field.name);
    return status_fail((struct cause){STATUS_THEME, subject});
  }
  memcpy(color, value.text, 8);
  return status_ok();
}

static struct status wallpaper_(const struct text* snapshot,
                                struct path* wallpaper)
{
  const struct status loaded =
      field_((struct field){snapshot, "wallpaper"}, wallpaper);
  if (loaded.code != STATUS_OK) {
    return loaded;
  }
  struct stat info;
  if (wallpaper->text[0] != '/' || stat(wallpaper->text, &info) != 0 ||
      !S_ISREG(info.st_mode))
  {
    return status_errno(wallpaper->text, ENOENT);
  }
  return status_ok();
}

static bool family_(struct slice families)
{
  while (families.length > 0) {
    if (equals_(trim_(split_(&families, ',')), FAMILY)) {
      return true;
    }
  }
  return false;
}

static struct status font_(struct path* font)
{
  const char* const argv[] = {"fc-match", "-f", "%{family}\n%{file}\n",
                              "Plus Jakarta Sans:style=SemiBold", NULL};
  struct output output;
  const struct status matched = command_capture(argv, &output);
  if (matched.code != STATUS_OK) {
    return matched;
  }
  struct slice rest = {output.text, output.length};
  const struct slice families = split_(&rest, '\n');
  const struct slice file = trim_(split_(&rest, '\n'));
  struct stat info;
  // fc-match answers with its closest font when the family is missing
  if (!family_(families) || file.length == 0 ||
      file.length >= sizeof font->text)
  {
    return status_fail((struct cause){STATUS_FONT, FAMILY});
  }
  memcpy(font->text, file.start, file.length);
  font->text[file.length] = '\0';
  if (stat(font->text, &info) != 0 || !S_ISREG(info.st_mode)) {
    return status_fail((struct cause){STATUS_FONT, FAMILY});
  }
  return status_ok();
}

static struct status location_(struct path* path)
{
  const char* config = getenv("XDG_CONFIG_HOME");
  if (config != NULL && config[0] == '/') {
    return fs_join((struct join){config, "osyx/bootscreen/theme.toml"}, path);
  }
  const char* home = getenv("HOME");
  if (home == NULL || home[0] != '/') {
    return status_fail((struct cause){STATUS_THEME, "HOME isn't set"});
  }
  return fs_join((struct join){home, ".config/osyx/bootscreen/theme.toml"},
                 path);
}

static struct status artwork_(struct theme* theme)
{
  const struct status icons = fs_resource("assets/icons", &theme->icons);
  if (icons.code != STATUS_OK) {
    return icons;
  }
  return fs_logo(&theme->logo);
}

struct status theme_read(struct text* snapshot)
{
  struct path path;
  const struct status located = location_(&path);
  if (located.code != STATUS_OK) {
    return located;
  }
  return fs_read(path.text, snapshot);
}

struct status theme_load(const char* output, struct theme* theme)
{
  struct text snapshot = {.length = 0};
  struct status status = theme_read(&snapshot);
  if (status.code == STATUS_OK) {
    status = color_((struct field){&snapshot, "tint"}, theme->tint);
  }
  if (status.code == STATUS_OK) {
    status = color_((struct field){&snapshot, "accent"}, theme->accent);
  }
  if (status.code == STATUS_OK) {
    status = wallpaper_(&snapshot, &theme->wallpaper);
  }
  if (status.code == STATUS_OK) {
    status = font_(&theme->font);
  }
  if (status.code == STATUS_OK) {
    status = artwork_(theme);
  }
  if (status.code != STATUS_OK) {
    return status;
  }
  const int length =
      snprintf(theme->output.text, sizeof theme->output.text, "%s", output);
  if (length < 0 || (size_t)length >= sizeof theme->output.text) {
    return status_errno(output, ENAMETOOLONG);
  }
  return status_ok();
}
