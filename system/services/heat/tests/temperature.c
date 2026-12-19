#include "temperature.h"

#include "check.h"

#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>

static void attribute_(const char* path, const char* value)
{
  const int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, 0600);
  check(fd >= 0);
  const size_t size = strlen(value);
  check(write(fd, value, size) == (ssize_t)size);
  check(close(fd) == 0);
}

static void follows_the_package_sensor_across_samples_(void)
{
  char path[] = "/tmp/heat-test-XXXXXX";
  check(mkdtemp(path));
  check(chdir(path) == 0);
  check(mkdir("hwmon0", 0700) == 0);
  attribute_("hwmon0/name", "pch_cannonlake\n");
  attribute_("hwmon0/temp1_label", "Package id 0\n");
  attribute_("hwmon0/temp1_input", "99000\n");
  check(temperature_open(".") == -1 && errno == ENODEV);

  attribute_("hwmon0/name", "coretemp\n");
  attribute_("hwmon0/temp1_label", "Core 0\n");
  check(temperature_open(".") == -1 && errno == ENODEV);
  attribute_("hwmon0/temp1_label", "Package id 0\n");
  const int sensor = temperature_open(".");
  check(sensor >= 0);
  int value;
  check(temperature_read(sensor, &value) == 0 && value == 99000);
  attribute_("hwmon0/temp1_input", "79001\n");
  check(temperature_read(sensor, &value) == 0 && value == 79001);
  check(close(sensor) == 0);

  check(unlink("hwmon0/name") == 0);
  check(unlink("hwmon0/temp1_label") == 0);
  check(unlink("hwmon0/temp1_input") == 0);
  check(rmdir("hwmon0") == 0);
  check(chdir("/") == 0);
  check(rmdir(path) == 0);
}

static void rejects_malformed_samples_(void)
{
  const int fd = memfd_create("temperature", MFD_CLOEXEC);
  check(fd >= 0);
  int value = 42;
  check(temperature_read(fd, &value) == -1 && errno == EINVAL);
  check(pwrite(fd, "80000x", 6, 0) == 6);
  check(temperature_read(fd, &value) == -1 && errno == EINVAL);
  check(pwrite(fd, "80000\0x", 7, 0) == 7);
  check(temperature_read(fd, &value) == -1 && errno == EINVAL);
  check(pwrite(fd, "2147483648", 10, 0) == 10);
  check(temperature_read(fd, &value) == -1 && errno == ERANGE);
  check(value == 42);
  check(close(fd) == 0);
}

int main(void)
{
  rejects_malformed_samples_();
  follows_the_package_sensor_across_samples_();
}
