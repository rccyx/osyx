#ifndef PLATE_TESTS_CHECK_HPP
#define PLATE_TESTS_CHECK_HPP

#include <cstdio>
#include <cstdlib>
#include <print>
#include <source_location>
#include <string_view>

inline void check(bool condition,
                  std::source_location where = std::source_location::current())
{
  if (!condition) {
    std::println(stderr, "{}:{}: {}: check failed", where.file_name(),
                 where.line(), where.function_name());
    std::abort();
  }
}

inline void
check_equal(std::string_view found, std::string_view wanted,
            std::source_location where = std::source_location::current())
{
  if (found != wanted) {
    std::println(stderr, "found \"{}\", wanted \"{}\"", found, wanted);
    check(false, where);
  }
}

#endif
