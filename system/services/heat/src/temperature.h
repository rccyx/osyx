#ifndef HEAT_TEMPERATURE_H
#define HEAT_TEMPERATURE_H

#include <stddef.h>

enum
{
  // a server with many cores and no package sensor still fits
  MAX_SENSORS = 256
};

// every sensor that says how hot the CPU is. a machine with two CPUs has two,
// and many ARM chips have one for each core
struct sensors
{
  int files[MAX_SENSORS];
  size_t count;
};

// looks in hwmon and thermal under this folder, /sys/class on a real machine.
// a negative errno when nothing was opened, -ENODEV when there's no CPU sensor.
// temperature_close closes them
__attribute__((warn_unused_result)) int
temperature_open(struct sensors* sensors, const char* class);
void temperature_close(struct sensors* sensors);

// the hottest one. a negative errno when none of them answered
__attribute__((warn_unused_result)) int
temperature_read(const struct sensors* sensors, int* millidegrees);

#endif
