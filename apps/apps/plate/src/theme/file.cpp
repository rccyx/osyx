#include "theme/file.hpp"

#include <cerrno>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <ios>
#include <iterator>
#include <ryx/result.hpp>
#include <string>
#include <system_error>

namespace plate {
ryx::Result<std::string, std::error_code>
read_text(const std::filesystem::path& path)
{
  errno = 0;
  std::ifstream file(path, std::ios::binary);
  if (!file) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  return ryx::ok(std::string(std::istreambuf_iterator<char>{file}, {}));
}

std::filesystem::path settings_folder()
{
  const char* const config = std::getenv("XDG_CONFIG_HOME");
  if (config != nullptr && *config == '/') {
    return std::filesystem::path(config) / "osyx/plate";
  }
  const char* const home = std::getenv("HOME");
  return std::filesystem::path(home == nullptr ? "/" : home) /
         ".config/osyx/plate";
}
}
