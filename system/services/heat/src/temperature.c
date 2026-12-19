#include "temperature.h"

#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static int read_text_(int fd, char* buffer, size_t size)
{
  ssize_t count;
  do {
    count = pread(fd, buffer, size - 1, 0);
  } while (count < 0 && errno == EINTR);
  if (count < 0)
    return -1;
  if (count == 0 || (size_t)count == size - 1 ||
      memchr(buffer, 0, (size_t)count))
  {
    errno = EINVAL;
    return -1;
  }
  buffer[count] = '\0';
  if (buffer[count - 1] == '\n')
    buffer[count - 1] = '\0';
  return 0;
}

static int read_attribute_(int directory, const char* name, char* buffer,
                           size_t size)
{
  int fd = openat(directory, name, O_RDONLY | O_CLOEXEC);
  if (fd < 0)
    return -1;
  int result = read_text_(fd, buffer, size);
  int saved = errno;
  close(fd);
  errno = saved;
  return result;
}

static int package_input_(int directory)
{
  char value[64];
  if (read_attribute_(directory, "name", value, sizeof(value)) < 0)
    return -errno;
  if (strcmp(value, "coretemp"))
    return -ENODEV;

  // temp1 can be a core sensor on systems without a package reading
  if (read_attribute_(directory, "temp1_label", value, sizeof(value)) < 0)
    return -errno;
  const char prefix[] = "Package id ";
  if (strncmp(value, prefix, sizeof(prefix) - 1))
    return -ENODEV;
  const int fd = openat(directory, "temp1_input", O_RDONLY | O_CLOEXEC);
  return fd < 0 ? -errno : fd;
}

static int find_package_(DIR* directory)
{
  const int root = dirfd(directory);
  if (root < 0)
    return -errno;
  int failure = -ENODEV;
  for (;;) {
    errno = 0;
    const struct dirent* entry = readdir(directory);
    if (!entry)
      return errno ? -errno : failure;
    if (strncmp(entry->d_name, "hwmon", sizeof("hwmon") - 1))
      continue;
    const int chip =
        openat(root, entry->d_name, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (chip < 0) {
      if (errno != ENOENT)
        failure = -errno;
      continue;
    }
    const int sensor = package_input_(chip);
    close(chip);
    if (sensor >= 0)
      return sensor;
    if (sensor != -ENODEV && sensor != -ENOENT)
      failure = sensor;
  }
}

int temperature_open(const char* hwmon)
{
  DIR* directory = opendir(hwmon);
  if (!directory)
    return -1;
  const int sensor = find_package_(directory);
  closedir(directory);
  if (sensor < 0) {
    errno = -sensor;
    return -1;
  }
  return sensor;
}

int temperature_read(int fd, int* millidegrees)
{
  char value[64];
  if (read_text_(fd, value, sizeof(value)) < 0)
    return -1;
  char* end;
  errno = 0;
  long reading = strtol(value, &end, 10);
  if (errno)
    return -1;
  if (reading < INT_MIN || reading > INT_MAX) {
    errno = ERANGE;
    return -1;
  }
  if (end == value || *end) {
    errno = EINVAL;
    return -1;
  }
  *millidegrees = (int)reading;
  return 0;
}
