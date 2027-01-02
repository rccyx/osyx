#include "units.h"

#include "check.h"

#include <stddef.h>

static void times_are_seconds_(void)
{
  unsigned seconds;
  check(read_duration("10s", &seconds) && seconds == 10);
  check(read_duration("5m", &seconds) && seconds == 300);
  check(read_duration("1.5h", &seconds) && seconds == 5400);
  check(read_duration("30 d", &seconds) && seconds == 2592000);
}

static void temperatures_are_celsius_(void)
{
  unsigned celsius;
  check(read_temperature("80C", &celsius) && celsius == 80);
  check(read_temperature("176F", &celsius) && celsius == 80);
  check(!read_temperature("31F", &celsius));
}

static void shares_and_sizes_are_understood_(void)
{
  double percent;
  check(read_percentage("7.5%", &percent) && percent == 7.5);
  check(!read_percentage("101%", &percent));
  uint64_t bytes;
  check(read_size("500MB", &bytes) && bytes == UINT64_C(500) << 20);
  check(read_size("20GB", &bytes) && bytes == UINT64_C(20) << 30);
  check(read_size("0.5TB", &bytes) && bytes == UINT64_C(512) << 30);
}

static void anything_else_is_refused_(void)
{
  const char* const wrong[] = {"",     "10",    "s",      "10 seconds", "-5s",
                               " 5s",  "1.5s",  "nan%",   "inf GB",     "2gb",
                               "2GBs", "9e99d", "9e99GB", "9e99C",      "5s "};
  for (size_t i = 0; i < sizeof(wrong) / sizeof(*wrong); i++) {
    unsigned number;
    double percent;
    uint64_t bytes;
    check(!read_duration(wrong[i], &number));
    check(!read_temperature(wrong[i], &number));
    check(!read_percentage(wrong[i], &percent));
    check(!read_size(wrong[i], &bytes));
  }
}

int main(void)
{
  times_are_seconds_();
  temperatures_are_celsius_();
  shares_and_sizes_are_understood_();
  anything_else_is_refused_();
}
