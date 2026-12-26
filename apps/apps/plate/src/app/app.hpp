#ifndef PLATE_APP_APP_HPP
#define PLATE_APP_APP_HPP

#include <filesystem>
#include <optional>
#include <ryx/result.hpp>
#include <string>

namespace plate {
struct Diagnostic
{
  std::string message;
  std::optional<std::filesystem::path> path;
  std::string cause;
};

using RunOutcome = ryx::Result<void, Diagnostic>;

[[nodiscard]] RunOutcome run();
}

#endif
