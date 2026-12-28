#ifndef LAUNCHER_CONFIG_WEB_HPP
#define LAUNCHER_CONFIG_WEB_HPP

#include "config/table.hpp"

#include <QString>
#include <QStringList>
#include <ryx/result.hpp>

namespace launcher::config {

[[nodiscard]] bool filled(const QString& value);
[[nodiscard]] ryx::Result<QStringList, QString>
web_command(const toml::table& table);

}

#endif
