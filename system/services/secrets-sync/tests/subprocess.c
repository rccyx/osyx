#include "check.h"
#include "process.h"

#include <errno.h> // IWYU pragma: keep
#include <string.h>

static void distinguishes_missing_executable_from_nonzero_exit_(void)
{
  struct child missing =
      run((const char* const[]){"/dev/null/missing", NULL}, -1);
  check(missing.launch_error == ENOTDIR);
  check(missing.output < 0 && missing.error < 0);
  struct child failed = run((const char* const[]){"/usr/bin/false", NULL}, -1);
  check(!failed.launch_error && failed.status == 1);
  close_child(&failed);
}

static void captures_binary_output_(void)
{
  struct child child =
      run((const char* const[]){"/usr/bin/printf", "one\\0two", NULL}, -1);
  check(!child.launch_error && !child.status);
  size_t length = 0;
  char* bytes = read_stream(child.output, &length);
  check(bytes && length == 7 && !memcmp(bytes, "one\0two", 7));
  free(bytes);
  close_child(&child);
}

int main(void)
{
  distinguishes_missing_executable_from_nonzero_exit_();
  captures_binary_output_();
  return 0;
}
