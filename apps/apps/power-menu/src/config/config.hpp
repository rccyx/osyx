#ifndef POWER_CONFIG_CONFIG_HPP
#define POWER_CONFIG_CONFIG_HPP

#include "action/action.hpp"
#include "config/table.hpp"

#include <QByteArray>
#include <QColor>
#include <QDir>
#include <QString>
#include <QStringList>
#include <array>
#include <ryx/ryx.hpp>

namespace power::config {

using Commands = std::array<QStringList, ACTIONS.size()>;

[[nodiscard]] inline QString folder()
{
  return QDir::home().filePath(".config/osyx/power-menu");
}

[[nodiscard]] ryx::Result<Commands, QString>
parse_commands(const QByteArray& document);
[[nodiscard]] ryx::Result<QColor, QString> parse_theme(const QByteArray& document);

[[nodiscard]] inline auto load_commands(const QString& path)
{
  return ryx::run<"CommandsUnreadable">([path] { return read(path); })
      .msg<"can't read the actions">()
      .next<"CommandsInvalid">(parse_commands)
      .msg<"can't use the actions">()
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
