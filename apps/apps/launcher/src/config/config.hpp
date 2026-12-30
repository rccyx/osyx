#ifndef LAUNCHER_CONFIG_CONFIG_HPP
#define LAUNCHER_CONFIG_CONFIG_HPP

#include "settings/table.hpp"

#include <QByteArray>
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

}

namespace launcher::config {

[[nodiscard]] ryx::Result<QVector<App>, QString>
parse_apps(const QByteArray& document);

[[nodiscard]] inline auto load_apps(const QString& path)
{
  return ryx::run<"AppsUnreadable">([path] { return osyx::settings::read(path); })
      .msg<"can't read the app list">()
      .next<"AppsInvalid">(parse_apps)
      .msg<"can't use the app list">()
      .ctx(path);
}

}

#endif
