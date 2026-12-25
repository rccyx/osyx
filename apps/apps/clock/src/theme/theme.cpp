#include "theme/theme.hpp"

#include <array>
#include <charconv>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <ios>
#include <ryx/result.hpp>
#include <string>
#include <string_view>
#include <system_error>
#include <toml++/toml.hpp>

namespace clock_app {
namespace {
constexpr std::size_t max_theme_bytes = 4096;

ThemeError _invalid(std::string_view reason)
{
  return {.reason = std::string(reason)};
}

ryx::Result<Color, ThemeError> _parse_color(std::string_view value)
{
  if (value.size() != 7 || value.front() != '#') {
    return ryx::err(_invalid(value));
  }
  unsigned int rgb = 0;
  const auto* const end = value.data() + value.size();
  const auto parsed = std::from_chars(value.data() + 1, end, rgb, 16);
  if (parsed.ec != std::errc{} || parsed.ptr != end) {
    return ryx::err(_invalid(value));
  }
  constexpr double channel_max = 255.0;
  return ryx::ok(Color{.r = static_cast<double>((rgb >> 16U) & 255U) / channel_max,
                       .g = static_cast<double>((rgb >> 8U) & 255U) / channel_max,
                       .b = static_cast<double>(rgb & 255U) / channel_max});
}
}

ryx::Result<Theme, ThemeError> parse_theme(std::string_view input)
{
  if (input.size() > max_theme_bytes) {
    return ryx::err(_invalid("file exceeds 4096 bytes"));
  }
  const auto parsed = toml::parse(input);
  if (!parsed) {
    return ryx::err(_invalid(parsed.error().description()));
  }
  const auto& document = parsed.table();
  const auto* table = document["theme"].as_table();
  constexpr std::array<std::string_view, 6> names{
      "foreground", "accent", "muted", "success", "warning", "error"};
  if (table == nullptr || document.size() != 1 || table->size() != names.size()) {
    return ryx::err(
        _invalid("[theme] requires foreground, accent, muted, success, "
                 "warning and error"));
  }
  Theme theme;
  const std::array<Color*, names.size()> colors{&theme.foreground, &theme.accent,
                                                &theme.muted,      &theme.success,
                                                &theme.warning,    &theme.error};
  for (std::size_t index = 0; index < names.size(); ++index) {
    const auto value = (*table)[names.at(index)].value<std::string_view>();
    if (!value) {
      return ryx::err(_invalid(names.at(index)));
    }
    auto color = _parse_color(*value);
    if (!color) {
      return ryx::err(color.error());
    }
    *colors.at(index) = *color;
  }
  return ryx::ok(theme);
}

ryx::Result<Theme, ThemeError> read_theme(const std::filesystem::path& path)
{
  std::ifstream file(path, std::ios::binary);
  if (!file) {
    return ryx::err(ThemeError{.reason = "cannot read theme " + path.string()});
  }
  std::array<char, max_theme_bytes + 1> contents{};
  file.read(contents.data(), static_cast<std::streamsize>(contents.size()));
  if (file.bad() || (file.fail() && !file.eof())) {
    return ryx::err(ThemeError{.reason = "cannot read theme " + path.string()});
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
