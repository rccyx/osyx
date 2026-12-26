#include "theme/theme.hpp"

#include <array>
#include <charconv>
#include <cstddef>
#include <cstdlib>
#include <expected>
#include <filesystem>
#include <fstream>
#include <ios>
#include <ryx/result.hpp>
#include <string_view>
#include <system_error>
#include <toml++/toml.hpp> // IWYU pragma: keep

namespace clock_app {
namespace {
constexpr std::size_t MAX_THEME_BYTES = 4096;

std::unexpected<std::error_code> _invalid()
{
  return ryx::err(std::make_error_code(std::errc::invalid_argument));
}

ryx::Result<Color, std::error_code> _parse_color(std::string_view value)
{
  if (value.size() != 7 || value.front() != '#') {
    return _invalid();
  }
  unsigned int rgb = 0;
  const auto* const end = value.data() + value.size();
  const auto parsed = std::from_chars(value.data() + 1, end, rgb, 16);
  if (parsed.ec != std::errc{} || parsed.ptr != end) {
    return _invalid();
  }
  constexpr double channel_max = 255.0;
  return ryx::ok(Color{.r = static_cast<double>((rgb >> 16U) & 255U) / channel_max,
                       .g = static_cast<double>((rgb >> 8U) & 255U) / channel_max,
                       .b = static_cast<double>(rgb & 255U) / channel_max});
}

ryx::Result<Theme, std::error_code> _read_colors(const toml::table& table)
{
  constexpr std::array<std::string_view, 6> names{
      "foreground", "accent", "muted", "success", "warning", "error"};
  if (table.size() != names.size()) {
    return _invalid();
  }
  Theme theme;
  const std::array<Color*, names.size()> colors{&theme.foreground, &theme.accent,
                                                &theme.muted,      &theme.success,
                                                &theme.warning,    &theme.error};
  for (std::size_t index = 0; index < names.size(); ++index) {
    const auto color =
        _parse_color(table[names.at(index)].value_or(std::string_view{}));
    if (!color) {
      return ryx::err(color.error());
    }
    *colors.at(index) = *color;
  }
  return ryx::ok(theme);
}
}

ryx::Result<Theme, std::error_code> parse_theme(std::string_view input)
{
  if (input.size() > MAX_THEME_BYTES) {
    return _invalid();
  }
  const auto parsed = toml::parse(input);
  if (!parsed) {
    return _invalid();
  }
  const auto& document = parsed.table();
  const auto* table = document["theme"].as_table();
  if (table == nullptr || document.size() != 1) {
    return _invalid();
  }
  return _read_colors(*table);
}

ryx::Result<Theme, std::error_code> read_theme(const std::filesystem::path& path)
{
  std::ifstream file(path, std::ios::binary);
  std::array<char, MAX_THEME_BYTES + 1> contents{};
  file.read(contents.data(), static_cast<std::streamsize>(contents.size()));
  if (file.bad() || (file.fail() && !file.eof())) {
    return ryx::err(std::make_error_code(std::errc::io_error));
  }
  return parse_theme(
      std::string_view(contents.data(), static_cast<std::size_t>(file.gcount())));
}

std::filesystem::path theme_path()
{
  const char* const xdg = std::getenv("XDG_CONFIG_HOME");
  if (xdg != nullptr && *xdg == '/') {
    return std::filesystem::path(xdg) / "osyx/clock/theme.toml";
  }
  const char* const home = std::getenv("HOME");
  if (home != nullptr && *home == '/') {
    return std::filesystem::path(home) / ".config/osyx/clock/theme.toml";
  }
  return {};
}
}
