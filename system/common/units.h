#ifndef SERVICES_UNITS_H
#define SERVICES_UNITS_H
#include <stdbool.h>
#include <stdint.h>

// what people write in system.toml, like "10s". false means the text is
// something else, and then the output isn't touched

// "10s", "5m", "2h" or "30d", in whole seconds
__attribute__((warn_unused_result)) bool read_duration(const char* text,
                                                       unsigned* seconds);
// "80C" or "176F", in whole degrees Celsius
__attribute__((warn_unused_result)) bool read_temperature(const char* text,
                                                          unsigned* celsius);
// "15%" or "7.5%", up to 100
__attribute__((warn_unused_result)) bool read_percentage(const char* text,
                                                         double* percent);
// "500MB", "20GB" or "1TB"
__attribute__((warn_unused_result)) bool read_size(const char* text,
                                                   uint64_t* bytes);
#endif
