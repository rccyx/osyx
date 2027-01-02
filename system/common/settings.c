#include "settings.h"

#include <errno.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/inotify.h>
#include <unistd.h>

static const char FILE_NAME[] = "system.toml";

// a typo in a section's name would silently turn all of it off
static const char* const SECTIONS[] = {
    "audio",   "battery",       "disk",         "dnd",   "heat",
    "network", "notifications", "secrets-sync", "usage", "usb"};

static const struct settings_status FINE = {.code = SETTINGS_OK};

// what the file says so far. it only counts once all of it is right
struct draft
{
  const struct section* section;
  void* values;
  bool enabled;
};

static struct settings_status unreadable_(int errnum)
{
  return (struct settings_status){.code = SETTINGS_UNREADABLE,
                                  .errnum = errnum};
}

static struct settings_status mistaken_(struct entry entry, const char* wrong)
{
  struct settings_status status = {.code = SETTINGS_MISTAKEN};
  if (asprintf(&status.problem, "%s line %d, %s %s", FILE_NAME,
               entry.value.lineno, entry.name, wrong) < 0)
    return unreadable_(ENOMEM);
  return status;
}

static struct settings_status read_entry_(struct draft* draft,
                                          struct entry entry)
{
  static const struct option ENABLED = {.name = "enabled", .kind = SWITCH};
  const struct option* option = NULL;
  void* field = NULL;
  if (!strcmp(entry.name, ENABLED.name)) {
    option = &ENABLED;
    field = &draft->enabled;
  }
  for (size_t i = 0; !option && i < draft->section->count; i++) {
    const struct option* candidate = &draft->section->options[i];
    if (strcmp(entry.name, candidate->name) != 0)
      continue;
    option = candidate;
    field = (char*)draft->values + candidate->offset;
  }
  if (!option)
    return mistaken_(entry, "isn't something this section has");
  if (read_option((struct slot){option, field}, entry.value))
    return FINE;
  return mistaken_(entry, option->kind == SWITCH ? "has to be true or false"
                                                 : option->expects);
}

// a table that isn't in the file is the same as an empty one
static struct settings_status find_table_(struct entry* table,
                                          toml_datum_t file)
{
  table->value = toml_get(file, table->name);
  return table->value.type == TOML_TABLE || table->value.type == TOML_UNKNOWN
             ? FINE
             : mistaken_(*table, "has to be a section");
}

static struct settings_status read_section_(struct draft* draft,
                                            toml_datum_t file)
{
  const struct section* section = draft->section;
  struct entry table = {.name = section->name};
  struct settings_status status = find_table_(&table, file);
  for (int32_t i = 0; status.code == SETTINGS_OK && i < table.value.u.tab.size;
       i++)
    status = read_entry_(draft, (struct entry){table.value.u.tab.key[i],
                                               table.value.u.tab.value[i]});
  if (status.code != SETTINGS_OK || !section->conflict)
    return status;
  const char* wrong = section->conflict(draft->values);
  return wrong ? mistaken_(table, wrong) : FINE;
}

static struct settings_status read_group_(struct draft* draft,
                                          toml_datum_t file)
{
  const struct section* section = draft->section;
  if (!section->group)
    return FINE;
  struct entry table = {.name = section->group};
  const struct settings_status status = find_table_(&table, file);
  if (status.code != SETTINGS_OK)
    return status;
  for (int32_t i = 0; i < table.value.u.tab.size; i++) {
    const struct entry member = {table.value.u.tab.key[i],
                                 table.value.u.tab.value[i]};
    const char* wrong = section->read_member(member, draft->values);
    if (wrong)
      return mistaken_(member, wrong);
  }
  return FINE;
}

static bool known_(const char* name)
{
  for (size_t i = 0; i < sizeof(SECTIONS) / sizeof(*SECTIONS); i++)
    if (!strcmp(SECTIONS[i], name))
      return true;
  return false;
}

static struct settings_status check_names_(toml_datum_t file)
{
  for (int32_t i = 0; i < file.u.tab.size; i++) {
    const struct entry entry = {file.u.tab.key[i], file.u.tab.value[i]};
    if (known_(entry.name))
      continue;
    struct settings_status status =
        mistaken_(entry, "isn't a section OSyx knows");
    if (status.code == SETTINGS_MISTAKEN)
      status.code = SETTINGS_BROKEN;
    return status;
  }
  return FINE;
}

static struct settings_status broken_(const char* error)
{
  struct settings_status status = {.code = SETTINGS_BROKEN};
  if (asprintf(&status.problem, "%s, %.*s", FILE_NAME,
               (int)strcspn(error, "\n"), error) < 0)
    return unreadable_(ENOMEM);
  return status;
}

static struct settings_status read_toml_(struct draft* draft, FILE* file)
{
  toml_option_t options = toml_default_option();
  options.check_utf8 = true;
  toml_set_option(options);
  const toml_result_t toml = toml_parse_file(file);
  struct settings_status status =
      toml.ok ? check_names_(toml.toptab) : broken_(toml.errmsg);
  if (status.code == SETTINGS_OK)
    status = read_section_(draft, toml.toptab);
  if (status.code == SETTINGS_OK)
    status = read_group_(draft, toml.toptab);
  toml_free(toml);
  return status;
}

static struct settings_status load_(struct settings* settings)
{
  const struct section* section = &settings->section;
  struct draft draft = {.section = section,
                        .values = malloc(section->size),
                        .enabled = true};
  if (!draft.values)
    return unreadable_(ENOMEM);
  mempcpy(draft.values, section->defaults, section->size);
  struct settings_status status = FINE;
  FILE* file = fopen(settings->path, "re");
  if (file) {
    status = read_toml_(&draft, file);
    fclose(file);
  }
  else if (errno != ENOENT) {
    status = unreadable_(errno);
  }
  if (status.code == SETTINGS_OK) {
    settings->changed =
        settings->enabled != draft.enabled ||
        memcmp(section->values, draft.values, section->size) != 0;
    settings->enabled = draft.enabled;
    mempcpy(section->values, draft.values, section->size);
  }
  free(draft.values);
  status.where = status.code == SETTINGS_BROKEN ? "file" : section->name;
  return status;
}

static struct settings_status watch_(struct settings* settings,
                                     const char* folder)
{
  settings->watch = inotify_init1(IN_NONBLOCK | IN_CLOEXEC);
  // editors replace the file, so only its folder can be watched. some move the
  // old one away first, and that isn't the same as deleting it
  if (settings->watch >= 0 &&
      inotify_add_watch(settings->watch, folder,
                        IN_CLOSE_WRITE | IN_MOVED_TO | IN_DELETE |
                            IN_ONLYDIR) >= 0)
    return FINE;
  const struct settings_status status = {.code = SETTINGS_UNWATCHED,
                                         .errnum = errno};
  if (settings->watch >= 0)
    close(settings->watch);
  settings->watch = -1;
  return status;
}

struct settings_status settings_open(struct settings* settings,
                                     struct section section)
{
  *settings =
      (struct settings){.section = section, .watch = -1, .enabled = true};
  mempcpy(section.values, section.defaults, section.size);
  const char* config = getenv("XDG_CONFIG_HOME");
  const bool absolute = config && *config == '/';
  const char* base = absolute ? config : getenv("HOME");
  if (!base)
    return unreadable_(ENOENT);
  char* folder = NULL;
  if (asprintf(&folder, "%s%s/osyx", base, absolute ? "" : "/.config") < 0)
    return unreadable_(ENOMEM);
  if (asprintf(&settings->path, "%s/%s", folder, FILE_NAME) < 0) {
    settings->path = NULL;
    free(folder);
    return unreadable_(ENOMEM);
  }
  // watching first, so nothing saved while it reads is missed
  const struct settings_status watched = watch_(settings, folder);
  free(folder);
  const struct settings_status status = load_(settings);
  return status.code == SETTINGS_OK ? watched : status;
}

static bool names_file_(const char* events, size_t size)
{
  bool found = false;
  for (size_t offset = 0; offset < size;) {
    const struct inotify_event* event = (const void*)(events + offset);
    found = found || (event->mask & IN_Q_OVERFLOW) ||
            (event->len && !strcmp(event->name, FILE_NAME));
    offset += sizeof(*event) + event->len;
  }
  return found;
}

struct settings_status settings_refresh(struct settings* settings)
{
  settings->changed = false;
  _Alignas(struct inotify_event) char events[4096];
  bool saved = false;
  ssize_t size;
  while ((size = read(settings->watch, events, sizeof(events))) > 0)
    saved = names_file_(events, (size_t)size) || saved;
  if (size < 0 && errno != EAGAIN && errno != EINTR)
    return unreadable_(errno);
  return saved ? load_(settings) : FINE;
}

void settings_close(struct settings* settings)
{
  if (settings->watch >= 0)
    close(settings->watch);
  settings->watch = -1;
  free(settings->path);
  settings->path = NULL;
}

void settings_log(const char* service, struct settings_status status)
{
  switch (status.code) {
    case SETTINGS_OK:
      return;
    case SETTINGS_UNWATCHED:
      dprintf(STDERR_FILENO, "%s: watch ~/.config/osyx: %s\n", service,
              strerror(status.errnum));
      return;
    case SETTINGS_UNREADABLE:
      dprintf(STDERR_FILENO, "%s: read %s: %s\n", service, FILE_NAME,
              strerror(status.errnum));
      return;
    case SETTINGS_BROKEN:
    case SETTINGS_MISTAKEN:
      dprintf(STDERR_FILENO, "%s: %s, keeping what it had\n", service,
              status.problem);
      return;
  }
}

struct notification settings_notice(struct settings_status status)
{
  return (struct notification){.app = "settings",
                               .body = status.problem,
                               .tag = status.where,
                               .seconds = 10};
}
