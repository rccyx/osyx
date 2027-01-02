#include "options.h"

#include "check.h"

#include <string.h>

static const uint64_t GIB = UINT64_C(1) << 30;

// what "low" becomes, through the same reader system.toml goes through
static bool reads_(const char* value, struct room* room)
{
  char line[128];
  snprintf(line, sizeof(line), "low = %s", value);
  const toml_result_t toml = toml_parse(line, (int)strlen(line));
  check(toml.ok);
  struct disk_options options = {0};
  const struct section section = disk_section(&options);
  check(!strcmp(section.options[0].name, "low"));
  const bool fits = section.options[0].read(toml_get(toml.toptab, "low"), room);
  toml_free(toml);
  return fits;
}

static void shares_and_sizes_are_understood_(void)
{
  struct room low;
  check(reads_("\"7.5%\"", &low));
  check(low.share == 0.075 && low.bytes == UINT64_MAX);
  check(reads_("\"2GB\"", &low));
  check(low.share == 1 && low.bytes == 2 * GIB);
  check(reads_("{ below = \"15%\", at_most = \"20GB\" }", &low));
  check(low.share == 0.15 && low.bytes == 20 * GIB);
  check(reads_("{ at_most = \"3GB\" }", &low));
  check(low.share == 1 && low.bytes == 3 * GIB);
}

static void anything_else_is_refused_(void)
{
  const char* const wrong[] = {"15",
                               "\"\"",
                               "\"15\"",
                               "\"100%\"",
                               "\"0%\"",
                               "\"0GB\"",
                               "[\"15%\"]",
                               "{}",
                               "{ below = \"20GB\" }",
                               "{ at_most = \"15%\" }",
                               "{ above = \"15%\" }"};
  for (size_t i = 0; i < sizeof(wrong) / sizeof(*wrong); i++) {
    struct room low;
    check(!reads_(wrong[i], &low));
  }
}

int main(void)
{
  shares_and_sizes_are_understood_();
  anything_else_is_refused_();
}
