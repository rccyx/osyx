#ifndef PLATE_THEME_THEME_HPP
#define PLATE_THEME_THEME_HPP

#include <array>
#include <cstdint>
#include <filesystem>
#include <ryx/result.hpp>
#include <string>
#include <string_view>

namespace plate {
struct Color
{
  float r{}, g{}, b{};
  friend bool operator==(const Color&, const Color&) = default;
};

struct Theme
{
  std::string name;
  Color foreground;
  Color accent;
  Color muted;
  Color body;
  Color shade;
  std::string texture;
  friend bool operator==(const Theme&, const Theme&) = default;
};

struct Settings
{
  Theme theme;
  std::filesystem::path texture;
};

struct ThemeError
{
  std::string reason;
  [[nodiscard]] const std::string& message() const;
};

[[nodiscard]] ryx::Result<Settings, ThemeError>
parse_theme(std::string_view input);
[[nodiscard]] std::string display_name(std::string_view flavor);
}

#endif
