#ifndef CLOCK_THEME_THEME_HPP
#define CLOCK_THEME_THEME_HPP

#include <filesystem>
#include <optional>
#include <ryx/result.hpp>
#include <string>
#include <string_view>

namespace clock_app {
struct Color
{
  double r{}, g{}, b{};
};
struct Theme
{
  Color foreground{.r = 1.0, .g = 0.941, .b = 0.949};
  Color accent{.r = 1.0, .g = 0.725, .b = 0.741};
  Color muted{.r = 0.851, .g = 0.773, .b = 0.784};
  Color success{.r = 0.651, .g = 0.937, .b = 0.722};
  Color warning{.r = 1.0, .g = 0.878, .b = 0.604};
  Color error{.r = 1.0, .g = 0.639, .b = 0.639};
};
struct ThemeError
{
  std::string reason;
};

[[nodiscard]] ryx::Result<Theme, ThemeError> parse_theme(std::string_view input);
[[nodiscard]] ryx::Result<Theme, ThemeError>
read_theme(const std::filesystem::path& path);
[[nodiscard]] std::filesystem::path theme_path();

class ThemeWatcher final
{
private:
  Theme _theme{};
  std::filesystem::path _path;
  std::optional<std::filesystem::file_time_type> _stamp;

public:
  [[nodiscard]] const Theme& current() const;
  [[nodiscard]] bool refresh();
};
}
#endif
