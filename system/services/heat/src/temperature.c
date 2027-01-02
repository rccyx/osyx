#include "temperature.h"

#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

enum
{
  TEXT_BYTES = 64,
  // coretemp numbers its sensors after the cores
  MAX_CHANNELS = 256
};

struct chip
{
  const char* name;
  // how the labels start, the best one first
  const char* labels[2];
};

static const struct chip CHIPS[] = {
    // Intel before Sandy Bridge has no sensor for the whole package
    {"coretemp", {"Package id ", "Core "}},
    // Tctl is for the fans, and on the first Ryzens it's up to 27 degrees more
    // than the real one. only those have Tdie, everywhere else they're equal
    {"k10temp", {"Tdie", "Tctl"}},
    {"zenpower", {"Tdie", "Tctl"}}};

// how the names of thermal zones start, from the device trees in the kernel
static const char* const CORES[] = {
    "x86_pkg_temp", "cpu",    "ap-cpu", "bigcore", "littlecore",
    "big-cl",       "big-l",  "little", "cluster", "pwr-cluster",
    "atlas",        "apollo", "cls",    "mpu",     NULL};
// these chips only measure all of it at once
static const char* const WHOLE_CHIP[] = {"soc", "package", "main", NULL};

static int read_text_(int file, char text[static TEXT_BYTES])
{
  ssize_t size;
  do {
    size = pread(file, text, TEXT_BYTES - 1, 0);
  } while (size < 0 && errno == EINTR);
  if (size < 0)
    return -errno;
  if (size == 0 || size == TEXT_BYTES - 1 || memchr(text, 0, (size_t)size))
    return -EINVAL;
  text[size] = '\0';
  if (text[size - 1] == '\n')
    text[size - 1] = '\0';
  return 0;
}

struct attribute
{
  int folder;
  const char* name;
};

static int open_(struct attribute attribute)
{
  const int file =
      openat(attribute.folder, attribute.name, O_RDONLY | O_CLOEXEC);
  return file < 0 ? -errno : file;
}

static int read_attribute_(struct attribute attribute,
                           char text[static TEXT_BYTES])
{
  const int file = open_(attribute);
  if (file < 0)
    return file;
  const int rc = read_text_(file, text);
  close(file);
  return rc;
}

static bool starts_(const char* text, const char* prefix)
{
  return !strncmp(text, prefix, strlen(prefix));
}

static bool listed_(const char* name, const char* const* prefixes)
{
  for (; *prefixes; prefixes++)
    if (starts_(name, *prefixes))
      return true;
  return false;
}

struct search
{
  struct sensors* sensors;
  // why a sensor that's there couldn't be used, or zero
  int error;
};

static void add_(struct search* search, struct attribute input)
{
  struct sensors* sensors = search->sensors;
  if (sensors->count == MAX_SENSORS)
    return;
  const int file = open_(input);
  if (file >= 0)
    sensors->files[sensors->count++] = file;
  // a driver can go away while this looks around
  else if (file != -ENOENT && file != -ENODEV)
    search->error = file;
}

struct labeled
{
  int folder;
  const char* label;
};

static void add_labeled_(struct search* search, struct labeled wanted)
{
  for (int i = 1; i <= MAX_CHANNELS; i++) {
    char name[32];
    char label[TEXT_BYTES];
    snprintf(name, sizeof(name), "temp%d_label", i);
    if (read_attribute_((struct attribute){wanted.folder, name}, label) < 0 ||
        !starts_(label, wanted.label))
      continue;
    snprintf(name, sizeof(name), "temp%d_input", i);
    add_(search, (struct attribute){wanted.folder, name});
  }
}

static const struct chip* identify_(int folder)
{
  char name[TEXT_BYTES];
  if (read_attribute_((struct attribute){folder, "name"}, name) < 0)
    return NULL;
  for (size_t i = 0; i < sizeof(CHIPS) / sizeof(*CHIPS); i++)
    if (!strcmp(CHIPS[i].name, name))
      return &CHIPS[i];
  return NULL;
}

static void add_chip_(struct search* search, int folder)
{
  const struct chip* chip = identify_(folder);
  if (!chip)
    return;
  const size_t before = search->sensors->count;
  const size_t labels = sizeof(chip->labels) / sizeof(*chip->labels);
  for (size_t i = 0; i < labels && search->sensors->count == before; i++)
    add_labeled_(search, (struct labeled){folder, chip->labels[i]});
  // AMD before Ryzen has one sensor and no label for it
  if (search->sensors->count == before &&
      faccessat(folder, "temp1_label", F_OK, 0) < 0)
    add_(search, (struct attribute){folder, "temp1_input"});
}

static void add_core_zone_(struct search* search, int folder)
{
  char type[TEXT_BYTES];
  if (read_attribute_((struct attribute){folder, "type"}, type) >= 0 &&
      listed_(type, CORES))
    add_(search, (struct attribute){folder, "temp"});
}

static void add_whole_zone_(struct search* search, int folder)
{
  char type[TEXT_BYTES];
  if (read_attribute_((struct attribute){folder, "type"}, type) >= 0 &&
      listed_(type, WHOLE_CHIP))
    add_(search, (struct attribute){folder, "temp"});
}

struct place
{
  const char* class;
  const char* folder;
  const char* entries;
  void (*add)(struct search* search, int folder);
};

// the best place first, the next one only counts when it has nothing
static const struct place PLACES[] = {
    {.folder = "hwmon", .entries = "hwmon", .add = add_chip_},
    {.folder = "thermal", .entries = "thermal_zone", .add = add_core_zone_},
    {.folder = "thermal", .entries = "thermal_zone", .add = add_whole_zone_}};

static void look_(struct search* search, struct place place)
{
  char path[PATH_MAX];
  snprintf(path, sizeof(path), "%s/%s", place.class, place.folder);
  DIR* directory = opendir(path);
  if (!directory) {
    if (errno != ENOENT)
      search->error = -errno;
    return;
  }
  const struct dirent* entry;
  while ((entry = readdir(directory))) {
    if (!starts_(entry->d_name, place.entries))
      continue;
    const int folder = openat(dirfd(directory), entry->d_name,
                              O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (folder < 0)
      continue;
    place.add(search, folder);
    close(folder);
  }
  closedir(directory);
}

int temperature_open(struct sensors* sensors, const char* class)
{
  sensors->count = 0;
  struct search search = {.sensors = sensors};
  for (size_t i = 0; i < sizeof(PLACES) / sizeof(*PLACES) && !sensors->count;
       i++)
  {
    struct place place = PLACES[i];
    place.class = class;
    look_(&search, place);
  }
  if (sensors->count)
    return 0;
  return search.error ? search.error : -ENODEV;
}

void temperature_close(struct sensors* sensors)
{
  for (size_t i = 0; i < sensors->count; i++)
    close(sensors->files[i]);
  sensors->count = 0;
}

static int read_sensor_(int file, int* millidegrees)
{
  char text[TEXT_BYTES];
  const int rc = read_text_(file, text);
  if (rc < 0)
    return rc;
  char* end;
  errno = 0;
  const long reading = strtol(text, &end, 10);
  if (errno)
    return -errno;
  if (reading < INT_MIN || reading > INT_MAX)
    return -ERANGE;
  if (end == text || *end)
    return -EINVAL;
  *millidegrees = (int)reading;
  return 0;
}

int temperature_read(const struct sensors* sensors, int* millidegrees)
{
  int result = -ENODEV;
  for (size_t i = 0; i < sensors->count; i++) {
    int reading;
    const int rc = read_sensor_(sensors->files[i], &reading);
    if (rc) {
      // a core that's switched off doesn't answer, the others still do
      result = result ? rc : 0;
      continue;
    }
    if (result || reading > *millidegrees)
      *millidegrees = reading;
    result = 0;
  }
  return result;
}
