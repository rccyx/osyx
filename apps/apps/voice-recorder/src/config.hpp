#ifndef VOICE_CONFIG_HPP
#define VOICE_CONFIG_HPP

#include "settings/table.hpp"

#include <QByteArray>
#include <QDir>
#include <QString>
#include <ryx/ryx.hpp>

namespace voice::config {

[[nodiscard]] QString path(const QString& file);
[[nodiscard]] ryx::Result<QDir, QString> parse_folder(const QByteArray& document);

[[nodiscard]] inline auto load_folder()
{
  const auto file = path("config.toml");
  return ryx::run<"ConfigUnreadable">(
             [file] { return osyx::settings::read(file); })
      .msg<"can't read the config">()
      .next<"ConfigInvalid">(parse_folder)
      .msg<"can't use the config">()
      .ctx(file);
}

}

#endif
