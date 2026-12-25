#ifndef CLOCK_APP_APP_HPP
#define CLOCK_APP_APP_HPP

#include <filesystem>
#include <optional>
#include <ryx/result.hpp>
#include <string_view>
#include <system_error>

namespace clock_app {
struct Diagnostic
{
  std::string_view tag;
  std::string_view message;
  std::error_code cause;
  std::optional<std::filesystem::path> path;
};

using RunOutcome = ryx::Result<void, Diagnostic>;

[[nodiscard]] RunOutcome run();
[[nodiscard]] RunOutcome run_worker();
}

#endif
