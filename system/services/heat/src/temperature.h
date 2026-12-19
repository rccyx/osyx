#ifndef HEAT_TEMPERATURE_H
#define HEAT_TEMPERATURE_H

// caller closes the sensor descriptor
__attribute__((warn_unused_result)) int temperature_open(const char* hwmon);
__attribute__((warn_unused_result)) int temperature_read(int fd,
                                                         int* millidegrees);

#endif
