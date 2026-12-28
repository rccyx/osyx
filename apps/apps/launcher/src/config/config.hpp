#ifndef LAUNCHER_CONFIG_CONFIG_HPP
#define LAUNCHER_CONFIG_CONFIG_HPP

#include "config/table.hpp"

#include <QByteArray>
#include <QColor>
#include <QString>
#include <QStringList>
#include <QVector>
#include <ryx/ryx.hpp>

namespace launcher {

struct App
{
  QString name;
  QString icon;
  QStringList command;
  QStringList aliases;
};

// NOLINTBEGIN(misc-non-private-member-variables-in-classes)
struct Theme
{
  QColor background;
  QColor surface;
  QColor foreground;
  QColor muted;
  QColor accent;
  QColor border;

  bool operator==(const Theme&) const = default;
};
// NOLINTEND(misc-non-private-member-variables-in-classes)

}

namespace launcher::config {

[[nodiscard]] ryx::Result<QVector<App>, QString>
parse_apps(const QByteArray& document);
[[nodiscard]] ryx::Result<Theme, QString> parse_theme(const QByteArray& document);

[[nodiscard]] inline auto load_apps(const QString& path)
{
  return ryx::run<"AppsUnreadable">([path] { return read(path); })
      .msg<"can't read the app list">()
      .next<"AppsInvalid">(parse_apps)
      .msg<"can't use the app list">()
      .ctx(path);
}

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
