#include "errors/log.hpp"

#include <cstdio>
#include <cstdlib>
#include <ctime>
#include <filesystem>
#include <format>
#include <fstream>
#include <iomanip>
#include <ios>
#include <print>
#include <string_view>
#include <system_error>

namespace osyx::errors {

void keep(std::string_view app, std::string_view message)
{
  const char* const runtime = std::getenv("XDG_RUNTIME_DIR");
  if (runtime == nullptr || *runtime == '\0') {
    return;
  }
  const auto folder = std::filesystem::path(runtime) / "osyx";
  std::error_code ignored;
  std::filesystem::create_directory(folder, ignored);
  std::ofstream file(folder / std::format("{}.log", app), std::ios::app);
  const auto now = std::time(nullptr);
  std::tm local{};
  localtime_r(&now, &local);
  file << std::put_time(&local, "%F %T ") << message << '\n';
}

void report(std::string_view app, std::string_view message)
{
  const auto line = std::format("{}: {}", app, message);
  std::println(stderr, "{}", line);
  keep(app, line);
}

}
