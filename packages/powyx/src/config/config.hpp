#ifndef POWYX_CONFIG_CONFIG_HPP
#define POWYX_CONFIG_CONFIG_HPP

#include "error.hpp"
#include "model/action.hpp"

#include <array>
#include <filesystem>
#include <string>
#include <vector>

namespace config {

struct Config
{
  std::array<std::vector<std::string>, model::ACTIONS.size()> commands;
  std::string confirm;
};

[[nodiscard]] yx::Result<Config> load(const std::filesystem::path& directory);
[[nodiscard]] yx::Result<std::string> load_theme(const std::filesystem::path& directory);

} // namespace config

#endif // POWYX_CONFIG_CONFIG_HPP
