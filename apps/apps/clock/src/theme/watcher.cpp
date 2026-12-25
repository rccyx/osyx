#include "theme/theme.hpp"

#include <filesystem>
#include <system_error>

namespace clock_app {
const Theme& ThemeWatcher::current() const
{
  return _theme;
}

bool ThemeWatcher::refresh()
{
  const auto path = theme_path();
  if (path.empty()) {
    return false;
  }
  std::error_code error;
  const auto stamp = std::filesystem::last_write_time(path, error);
  if (error || (path == _path && _stamp == stamp)) {
    return false;
  }
  const auto loaded = read_theme(path);
  if (!loaded) {
    return false;
  }
  _path = path;
  _stamp = stamp;
  _theme = *loaded;
  return true;
}
}
