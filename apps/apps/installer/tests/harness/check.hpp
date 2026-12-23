#ifndef INSTALLER_TESTS_CHECK_HPP
#define INSTALLER_TESTS_CHECK_HPP

#include <cstdio>
#include <cstdlib>
#include <print>
#include <source_location>
#include <string_view>

[[noreturn]] inline void
fail(std::source_location where = std::source_location::current())
{
  std::println(stderr, "{}:{}: {}: check failed", where.file_name(), where.line(),
               where.function_name());
  std::abort();
}

inline void check(bool condition,
                  std::source_location where = std::source_location::current())
{
  if (!condition) {
    fail(where);
  }
}

inline void
check_equal(std::string_view found, std::string_view wanted,
            std::source_location where = std::source_location::current())
{
  if (found != wanted) {
    std::println(stderr, R"(found "{}", wanted "{}")", found, wanted);
    fail(where);
  }
}

#endif
