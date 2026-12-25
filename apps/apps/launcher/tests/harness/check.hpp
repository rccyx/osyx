#ifndef LAUNCHER_TESTS_CHECK_HPP
#define LAUNCHER_TESTS_CHECK_HPP

#include <cstdio>
#include <cstdlib>
#include <source_location>

inline void check(bool condition,
                  std::source_location where = std::source_location::current())
{
  if (!condition) {
    std::fprintf(stderr, "%s:%u: %s: check failed\n", where.file_name(),
                 where.line(), where.function_name());
    std::abort();
  }
}

#endif
