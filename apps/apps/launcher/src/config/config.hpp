#ifndef LAUNCHER_CONFIG_CONFIG_HPP
#define LAUNCHER_CONFIG_CONFIG_HPP

#include "config/document.hpp" // IWYU pragma: export

#include <QColor>
#include <QString>
#include <QStringList>
#include <QVector>
#include <ryx/ryx.hpp>
#include <utility>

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
parse_catalog(const Document& document);
[[nodiscard]] ryx::Result<Theme, QString> parse_theme(const Document& document);

[[nodiscard]] inline auto load_catalog(QString path)
{
  return ryx::run<"CatalogReadFailed">(
             [path = std::move(path)] { return read(path); })
      .msg<"cannot read the app list">()
      .next<"CatalogInvalid">(parse_catalog)
      .msg<"cannot use the app list">();
}

[[nodiscard]] inline auto load_theme(QString path)
{
  return ryx::run<"ThemeReadFailed">(
             [path = std::move(path)] { return read(path); })
      .msg<"cannot read the theme">()
      .next<"ThemeInvalid">(parse_theme)
      .msg<"cannot use the theme">();
}

}

#endif
