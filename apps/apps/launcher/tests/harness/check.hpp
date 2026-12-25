#ifndef LAUNCHER_TESTS_CHECK_HPP
#define LAUNCHER_TESTS_CHECK_HPP

#include <cstdio>
#include <cstdlib>
#include <print>
#include <source_location>

inline void check(bool condition,
                  std::source_location where = std::source_location::current())
{
  if (!condition) {
    std::println(stderr, "{}:{}: {}: check failed", where.file_name(),
                 where.line(), where.function_name());
    std::abort();
  }
}

#endif
