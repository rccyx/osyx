#include "temperature.h"

#include "check.h"

#include <errno.h>
#include <fcntl.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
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

struct fake
{
  const char* path;
  const char* value;
};

static char root[] = "/tmp/heat-test-XXXXXX";

static void empty_(void)
{
  check(system("rm -rf hwmon thermal") == 0);
}

// a list that ends with an empty one
static void machine_(const struct fake* files)
{
  empty_();
  check(mkdir("hwmon", 0700) == 0 && mkdir("thermal", 0700) == 0);
  for (; files->path; files++) {
    char folder[64];
    const char* name = strrchr(files->path, '/');
    check(snprintf(folder, sizeof(folder), "%.*s", (int)(name - files->path),
                   files->path) < (int)sizeof(folder));
    check(mkdir(folder, 0700) == 0 || errno == EEXIST);
    attribute_(files->path, files->value);
  }
}

static int hottest_(const struct fake* files)
{
  machine_(files);
  struct sensors sensors;
  int value;
  check(temperature_open(&sensors, ".") == 0);
  check(temperature_read(&sensors, &value) == 0);
  temperature_close(&sensors);
  return value;
}

static bool nothing_(const struct fake* files)
{
  machine_(files);
  struct sensors sensors;
  return temperature_open(&sensors, ".") == -ENODEV && !sensors.count;
}

static void intel_uses_the_package_(void)
{
  check(hottest_((const struct fake[]){
            {"hwmon/hwmon0/name", "nvme\n"},
            {"hwmon/hwmon0/temp1_label", "Composite\n"},
            {"hwmon/hwmon0/temp1_input", "99000\n"},
            {"hwmon/hwmon6/name", "coretemp\n"},
            {"hwmon/hwmon6/temp1_label", "Package id 0\n"},
            {"hwmon/hwmon6/temp1_input", "61000\n"},
            {"hwmon/hwmon6/temp2_label", "Core 0\n"},
            {"hwmon/hwmon6/temp2_input", "90000\n"},
            {"thermal/thermal_zone0/type", "x86_pkg_temp\n"},
            {"thermal/thermal_zone0/temp", "95000\n"},
            {0}}) == 61000);
}

static void old_intel_uses_the_hottest_core_(void)
{
  check(
      hottest_((const struct fake[]){{"hwmon/hwmon0/name", "coretemp\n"},
                                     {"hwmon/hwmon0/temp2_label", "Core 0\n"},
                                     {"hwmon/hwmon0/temp2_input", "50000\n"},
                                     {"hwmon/hwmon0/temp30_label", "Core 28\n"},
                                     {"hwmon/hwmon0/temp30_input", "70000\n"},
                                     {0}}) == 70000);
}

static void two_cpus_use_the_hotter_one_(void)
{
  check(hottest_((const struct fake[]){
            {"hwmon/hwmon0/name", "coretemp\n"},
            {"hwmon/hwmon0/temp1_label", "Package id 0\n"},
            {"hwmon/hwmon0/temp1_input", "50000\n"},
            {"hwmon/hwmon1/name", "coretemp\n"},
            {"hwmon/hwmon1/temp1_label", "Package id 1\n"},
            {"hwmon/hwmon1/temp1_input", "80000\n"},
            {0}}) == 80000);
}

static void ryzen_uses_tctl_(void)
{
  check(hottest_((const struct fake[]){{"hwmon/hwmon0/name", "k10temp\n"},
                                       {"hwmon/hwmon0/temp1_label", "Tctl\n"},
                                       {"hwmon/hwmon0/temp1_input", "64000\n"},
                                       {"hwmon/hwmon0/temp3_label", "Tccd1\n"},
                                       {"hwmon/hwmon0/temp3_input", "66000\n"},
                                       {0}}) == 64000);
}

static void first_ryzen_uses_the_real_temperature_(void)
{
  check(hottest_((const struct fake[]){{"hwmon/hwmon0/name", "k10temp\n"},
                                       {"hwmon/hwmon0/temp1_label", "Tctl\n"},
                                       {"hwmon/hwmon0/temp1_input", "84000\n"},
                                       {"hwmon/hwmon0/temp2_label", "Tdie\n"},
                                       {"hwmon/hwmon0/temp2_input", "64000\n"},
                                       {0}}) == 64000);
  check(hottest_((const struct fake[]){{"hwmon/hwmon0/name", "zenpower\n"},
                                       {"hwmon/hwmon0/temp1_label", "Tdie\n"},
                                       {"hwmon/hwmon0/temp1_input", "65000\n"},
                                       {"hwmon/hwmon0/temp2_label", "Tctl\n"},
                                       {"hwmon/hwmon0/temp2_input", "85000\n"},
                                       {0}}) == 65000);
}

static void old_amd_has_no_label_(void)
{
  check(hottest_((const struct fake[]){{"hwmon/hwmon0/name", "k10temp\n"},
                                       {"hwmon/hwmon0/temp1_input", "55125\n"},
                                       {0}}) == 55125);
}

static void arm_uses_its_cpu_zones_(void)
{
  // a Raspberry Pi
  check(hottest_((const struct fake[]){
            {"hwmon/hwmon0/name", "cpu_thermal\n"},
            {"hwmon/hwmon0/temp1_input", "48000\n"},
            {"thermal/thermal_zone0/type", "cpu-thermal\n"},
            {"thermal/thermal_zone0/temp", "48686\n"},
            {0}}) == 48686);
  // an RK3588
  check(hottest_((const struct fake[]){
            {"thermal/thermal_zone0/type", "package-thermal\n"},
            {"thermal/thermal_zone0/temp", "91000\n"},
            {"thermal/thermal_zone1/type", "bigcore0-thermal\n"},
            {"thermal/thermal_zone1/temp", "71000\n"},
            {"thermal/thermal_zone2/type", "littlecore-thermal\n"},
            {"thermal/thermal_zone2/temp", "60000\n"},
            {"thermal/thermal_zone3/type", "gpu-thermal\n"},
            {"thermal/thermal_zone3/temp", "92000\n"},
            {0}}) == 71000);
  // an Amlogic only has one for the whole chip
  check(hottest_((const struct fake[]){
            {"thermal/thermal_zone0/type", "soc-thermal\n"},
            {"thermal/thermal_zone0/temp", "52000\n"},
            {"thermal/thermal_zone1/type", "ddr-thermal\n"},
            {"thermal/thermal_zone1/temp", "60000\n"},
            {0}}) == 52000);
}

static void a_silent_core_is_skipped_(void)
{
  check(hottest_((const struct fake[]){
            {"thermal/thermal_zone0/type", "cpu0-thermal\n"},
            {"thermal/thermal_zone0/temp", "\n"},
            {"thermal/thermal_zone1/type", "cpu1-thermal\n"},
            {"thermal/thermal_zone1/temp", "-2000\n"},
            {0}}) == -2000);
}

static void other_sensors_are_not_the_cpu_(void)
{
  check(nothing_(
      (const struct fake[]){{"hwmon/hwmon0/name", "pch_cannonlake\n"},
                            {"hwmon/hwmon0/temp1_label", "Package id 0\n"},
                            {"hwmon/hwmon0/temp1_input", "99000\n"},
                            {"thermal/thermal_zone0/type", "acpitz\n"},
                            {"thermal/thermal_zone0/temp", "27800\n"},
                            {0}}));
  check(nothing_((const struct fake[]){{0}}));
  empty_();
  struct sensors sensors;
  check(temperature_open(&sensors, ".") == -ENODEV);
}

static void follows_a_sensor_that_comes_late_(void)
{
  check(nothing_((const struct fake[]){{0}}));
  machine_((const struct fake[]){{"hwmon/hwmon0/name", "coretemp\n"},
                                 {"hwmon/hwmon0/temp1_label", "Package id 0\n"},
                                 {"hwmon/hwmon0/temp1_input", "99000\n"},
                                 {0}});
  struct sensors sensors;
  int value;
  check(temperature_open(&sensors, ".") == 0);
  check(temperature_read(&sensors, &value) == 0 && value == 99000);
  attribute_("hwmon/hwmon0/temp1_input", "79001\n");
  check(temperature_read(&sensors, &value) == 0 && value == 79001);
  attribute_("hwmon/hwmon0/temp1_input", "");
  check(temperature_read(&sensors, &value) == -EINVAL && value == 79001);
  temperature_close(&sensors);
}

static void rejects_malformed_samples_(void)
{
  const int fd = memfd_create("temperature", MFD_CLOEXEC);
  check(fd >= 0);
  const struct sensors sensors = {.files = {fd}, .count = 1};
  int value = 42;
  check(temperature_read(&sensors, &value) == -EINVAL);
  check(pwrite(fd, "80000x", 6, 0) == 6);
  check(temperature_read(&sensors, &value) == -EINVAL);
  check(pwrite(fd, "80000\0x", 7, 0) == 7);
  check(temperature_read(&sensors, &value) == -EINVAL);
  check(pwrite(fd, "2147483648", 10, 0) == 10);
  check(temperature_read(&sensors, &value) == -ERANGE);
  check(value == 42);
  check(close(fd) == 0);
}

int main(void)
{
  rejects_malformed_samples_();
  check(mkdtemp(root) && chdir(root) == 0);
  intel_uses_the_package_();
  old_intel_uses_the_hottest_core_();
  two_cpus_use_the_hotter_one_();
  ryzen_uses_tctl_();
  first_ryzen_uses_the_real_temperature_();
  old_amd_has_no_label_();
  arm_uses_its_cpu_zones_();
  a_silent_core_is_skipped_();
  other_sensors_are_not_the_cpu_();
  follows_a_sensor_that_comes_late_();
  empty_();
  check(chdir("/") == 0 && rmdir(root) == 0);
}
