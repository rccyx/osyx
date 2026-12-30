#ifndef OSYX_SETTINGS_THEME_HPP
#define OSYX_SETTINGS_THEME_HPP

#include "settings/table.hpp"

#include <QByteArray>
#include <QColor>
#include <QString>
#include <optional>
#include <ryx/ryx.hpp>

namespace osyx::settings {

struct Theme
{
  QColor background;
  QColor surface;
  QColor foreground;
  QColor muted;
  QColor accent;
  QColor border;
  std::optional<QColor> danger = std::nullopt;

  bool operator==(const Theme&) const = default;
};

[[nodiscard]] ryx::Result<Theme, QString> parse_theme(const QByteArray& document);

[[nodiscard]] inline auto load_theme(const QString& path)
{
  return ryx::run<"ThemeUnreadable">([path] { return read(path); })
      .msg<"can't read the theme">()
      .next<"ThemeInvalid">(parse_theme)
      .msg<"can't use the theme">()
      .ctx(path);
}

}

#endif
